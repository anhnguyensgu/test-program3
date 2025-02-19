use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};
use anchor_spl::{associated_token::AssociatedToken, metadata::Metadata, token::Token};

use crate::{
    constants::{SEED_ESCROW_WALLET, SEED_NFT_STATE},
    curve_state::CurveState,
    error,
    events::nft::NftBought,
    math::{percentage, MathError},
    states::esrow_wallet::EscrowAccount,
    PlatformConfig,
};

#[derive(Accounts)]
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

    #[account(mut)]
    pub marketplace_config: Box<Account<'info, PlatformConfig>>,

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

pub fn buy_nft(ctx: Context<BuyNft>) -> Result<()> {
    if ctx.accounts.nft_state.locked == 1 {
        return Err(error::PermissionError::NftLocked.into());
    }

    let es_wallet = ctx.accounts.es_wallet.load()?;

    if matches!(es_wallet.verified, 1) && es_wallet.linked_wallet.key() != ctx.accounts.kol.key() {
        return Err(error::PermissionError::EscrowWalletUnauthorized.into());
    }

    if !matches!(es_wallet.verified, 1) && es_wallet.authority.key() != ctx.accounts.kol.key() {
        return Err(error::PermissionError::EscrowWalletUnauthorized.into());
    }

    let Some(profit) = ctx
        .accounts
        .nft_state
        .price
        .checked_sub(ctx.accounts.nft_state.last_price)
    else {
        return Err(MathError::SubError.into());
    };
    let platform_fee = percentage(
        profit,
        ctx.accounts.marketplace_config.platform_share.into(),
    )?;
    let cpi_accounts = Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: ctx.accounts.treasury.to_account_info(),
    };
    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    transfer(cpi_context, platform_fee)?;

    let owner_fee = percentage(profit, ctx.accounts.marketplace_config.owner_share.into())?;
    let cpi_accounts = Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: ctx.accounts.seller.to_account_info(),
    };
    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    transfer(cpi_context, owner_fee)?;

    let kol_fee = percentage(profit, ctx.accounts.marketplace_config.kol_share.into())?;
    let cpi_accounts = Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: ctx.accounts.kol.to_account_info(),
    };
    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    transfer(cpi_context, kol_fee)?;

    let last_price = ctx.accounts.nft_state.price;
    let seller = ctx.accounts.nft_state.owner;
    ctx.accounts.nft_state.owner = ctx.accounts.signer.key();
    ctx.accounts.nft_state.last_price = ctx.accounts.nft_state.price;
    ctx.accounts.nft_state.price += percentage(
        ctx.accounts.nft_state.price,
        ctx.accounts.marketplace_config.next_curve.into(),
    )?;

    emit!(NftBought {
        locked: ctx.accounts.nft_state.locked,
        price: ctx.accounts.nft_state.price,
        last_price,
        seller,
        buyer: ctx.accounts.nft_state.owner,
        kol: ctx.accounts.kol.key(),
        nft: ctx.accounts.mint.key(),
        xid: es_wallet.xid
    });

    Ok(())
}
