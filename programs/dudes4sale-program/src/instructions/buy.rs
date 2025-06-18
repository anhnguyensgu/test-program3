use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};
use anchor_spl::{associated_token::AssociatedToken, metadata::Metadata, token::Token};

use crate::{
    constants::{SEED_CONFIG, SEED_ESCROW_WALLET, SEED_LP, SEED_NFT_STATE},
    curve_state::CurveState,
    error,
    events::nft::NftBought,
    math::{percentage, MathError},
    states::esrow_wallet::EscrowAccount,
    PlatformConfig,
};

#[derive(Accounts)]
#[instruction(xid: u64)]
pub struct BuyNft<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    /// CHECK:: valid later
    #[account(mut)]
    pub mint: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, mint.key().as_ref()],
        bump,
    )]
    pub nft_state: Box<Account<'info, CurveState>>,

    #[account(
        mut,
        address = marketplace_config.treasury
    )]
    pub treasury: SystemAccount<'info>,

    #[account(
        mut,
        address = nft_state.owner
    )]
    pub seller: SystemAccount<'info>,

    #[account(mut)]
    pub kol: SystemAccount<'info>,

    #[account(seeds = [SEED_CONFIG], bump)]
    pub marketplace_config: Box<Account<'info, PlatformConfig>>,

    /// CHECK: checked by us
    #[account(
        mut,
        seeds = [SEED_LP, marketplace_config.key().as_ref()],
        bump,
    )]
    pub lp_wallet: AccountInfo<'info>,

    #[account(
        seeds = [SEED_ESCROW_WALLET, &es_wallet.load()?.xid.to_le_bytes()],
        bump,
    )]
    pub es_wallet: AccountLoader<'info, EscrowAccount>,

    pub token_program: Program<'info, Token>, // new
    pub associated_token_program: Program<'info, AssociatedToken>, // new
    pub tokenmeta_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>, // bew
    pub rent: Sysvar<'info, Rent>,
}

pub fn buy_nft(ctx: Context<BuyNft>, xid: u64) -> Result<()> {
    if ctx.accounts.nft_state.kol != xid {
        return Err(error::PermissionError::EscrowWalletUnauthorized.into());
    }

    let es_wallet = ctx.accounts.es_wallet.load()?;
    if es_wallet.xid != ctx.accounts.nft_state.kol {
        return Err(error::PermissionError::EscrowWalletUnauthorized.into());
    }

    if matches!(es_wallet.verified, 1) && es_wallet.linked_wallet.key() != ctx.accounts.kol.key() {
        return Err(error::PermissionError::EscrowWalletUnauthorized.into());
    }

    if !matches!(es_wallet.verified, 1) && es_wallet.authority.key() != ctx.accounts.kol.key() {
        return Err(error::PermissionError::EscrowWalletUnauthorized.into());
    }

    let mut current_price = ctx.accounts.nft_state.price;
    let mut locked = ctx.accounts.nft_state.locked;

    // if locked and not expired, should x3 price
    if ctx.accounts.nft_state.is_locked() {
        let Some(price_for_buy_now) = current_price.checked_mul(3) else {
            return Err(MathError::MulError.into());
        };
        current_price = price_for_buy_now;
        locked = 0;
    }

    let mut kol_fee = 0;
    let mut owner_fee = 0;
    if ctx.accounts.kol.lamports() == 0 {
        msg!("Kol wallet is empty, cannot proceed with the transaction.");
        let rent = ctx
            .accounts
            .rent
            .minimum_balance(ctx.accounts.kol.to_account_info().data_len());

        msg!("Rent exempt balance for kol {} wallet: {}", ctx.accounts.kol.key(),rent);
        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.kol.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, rent)?;
    }

    if ctx.accounts.nft_state.is_first_buy() {
        let platform_fee = percentage(current_price, 1)?;
        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.treasury.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, platform_fee)?;

        let profit = percentage(current_price, 99)?;
        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.lp_wallet.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, profit)?;
    } else if current_price <= ctx.accounts.nft_state.last_price {
        let platform_fee = percentage(current_price, 1)?;
        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.treasury.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, platform_fee)?;

        let profit = percentage(current_price, 99)?;
        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.seller.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, profit)?;
    } else {
        let last_price = ctx.accounts.nft_state.last_price;
        let platform_fee = percentage(last_price, 1)?;
        let Some(profit) = current_price.checked_sub(last_price) else {
            return Err(MathError::SubError.into());
        };

        let Some(profit) = profit.checked_sub(platform_fee) else {
            return Err(MathError::SubError.into());
        };

        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.treasury.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, platform_fee)?;

        kol_fee = percentage(profit, 50)?;
        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.kol.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, kol_fee)?;

        owner_fee = percentage(last_price, 99)?;
        let Some(owner_fee) = owner_fee.checked_add(percentage(profit, 50)?) else {
            return Err(MathError::SubError.into());
        };

        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.seller.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, owner_fee)?;
    }

    let last_price = current_price;
    let seller = ctx.accounts.nft_state.owner;
    ctx.accounts.nft_state.owner = ctx.accounts.signer.key();
    ctx.accounts.nft_state.last_price = last_price;
    let Some(current_price) = current_price.checked_add(percentage(
        current_price,
        ctx.accounts.marketplace_config.next_curve.into(),
    )?) else {
        return Err(MathError::AddError.into());
    };
    ctx.accounts.nft_state.price = current_price;
    ctx.accounts.nft_state.locked = locked;
    ctx.accounts.nft_state.edited = 0;
    ctx.accounts.nft_state.before_editing_price = current_price;

    emit!(NftBought {
        locked,
        price: ctx.accounts.nft_state.price,
        last_price,
        seller,
        buyer: ctx.accounts.nft_state.owner,
        kol: ctx.accounts.kol.key(),
        nft: ctx.accounts.mint.key(),
        xid: es_wallet.xid,
        kol_profit: kol_fee,
        owner_profit: owner_fee,
    });

    Ok(())
}
