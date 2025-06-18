use anchor_lang::{
    prelude::*,
    solana_program::{program::invoke_signed, system_instruction::transfer, sysvar::clock},
    system_program::Transfer,
};

use crate::{
    constants::{
        SEED_BID_DATA, SEED_BID_ESCROW, SEED_CONFIG, SEED_ESCROW_WALLET, SEED_LP, SEED_NFT_STATE,
    },
    error::PermissionError,
    events::bid::NftBidAccepted,
    math::{percentage, MathError},
    states::{bid::BidData, curve_state::CurveState, esrow_wallet::EscrowAccount, PlatformConfig},
};

#[derive(Accounts)]
#[instruction(xid: u64)]
pub struct AcceptBid<'info> {
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub authority: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, nft.key().as_ref()],
        bump,
    )]
    pub nft_state: Box<Account<'info, CurveState>>,

    #[account(
        mut,
        close = authority,
        seeds = [SEED_BID_DATA, nft.key().as_ref(), authority.key().as_ref()],
        bump,
        constraint = bid_data.authority == authority.key() @ PermissionError::BidUnauthorized
    )]
    pub bid_data: Account<'info, BidData>,

    /// CHECK: checked by us
    #[account(
        mut,
        seeds = [SEED_BID_DATA, nft.key().as_ref(), authority.key().as_ref(), SEED_BID_ESCROW],
        bump
    )]
    pub bid_escrow: AccountInfo<'info>,

    #[account(mut, address = nft_state.owner)]
    pub nft_owner: Signer<'info>,

    #[account(
        seeds = [SEED_ESCROW_WALLET, &es_wallet.load()?.xid.to_le_bytes()],
        bump,
        constraint = es_wallet.load()?.xid == xid @ PermissionError::EscrowWalletUnauthorized
    )]
    pub es_wallet: AccountLoader<'info, EscrowAccount>,

    #[account(mut)]
    pub kol: SystemAccount<'info>,

    #[account(
        mut,
        address = marketplace_config.treasury
    )]
    pub treasury: SystemAccount<'info>,

    /// CHECK: checked by us
    #[account(
        mut,
        seeds = [SEED_LP, marketplace_config.key().as_ref()],
        bump,
    )]
    pub lp_wallet: AccountInfo<'info>,

    #[account(seeds = [SEED_CONFIG], bump)]
    pub marketplace_config: Box<Account<'info, PlatformConfig>>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[allow(unused_variables)]
pub fn accept_bid(ctx: Context<AcceptBid>, xid: u64) -> Result<()> {
    let expiry = clock::Clock::get()?.unix_timestamp;
    require!(
        ctx.accounts.bid_data.expiry > expiry,
        PermissionError::BidExpired
    );

    require!(
        ctx.accounts.nft_state.is_locked(),
        PermissionError::NftUnlocked
    );

    let es_wallet = ctx.accounts.es_wallet.load()?;
    if es_wallet.xid != ctx.accounts.nft_state.kol {
        return Err(PermissionError::EscrowWalletUnauthorized.into());
    }

    if matches!(es_wallet.verified, 1) && es_wallet.linked_wallet.key() != ctx.accounts.kol.key() {
        return Err(PermissionError::EscrowWalletUnauthorized.into());
    }

    if !matches!(es_wallet.verified, 1) && es_wallet.authority.key() != ctx.accounts.kol.key() {
        return Err(PermissionError::EscrowWalletUnauthorized.into());
    }

    let nft_info = ctx.accounts.nft.to_account_info().key();
    let auth = ctx.accounts.authority.key();
    let seeds: &[&[u8]] = &[
        SEED_BID_DATA,
        nft_info.as_ref(),
        auth.as_ref(),
        SEED_BID_ESCROW,
        &[ctx.bumps.bid_escrow],
    ];

    if ctx.accounts.kol.lamports() == 0 {
        msg!("Kol wallet is empty, cannot proceed with the transaction.");
        let rent = ctx
            .accounts
            .rent
            .minimum_balance(ctx.accounts.kol.to_account_info().data_len());

        msg!(
            "Rent exempt balance for kol {} wallet: {}",
            ctx.accounts.kol.key(),
            rent
        );
        let cpi_accounts = Transfer {
            from: ctx.accounts.nft_owner.to_account_info(),
            to: ctx.accounts.kol.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        anchor_lang::system_program::transfer(cpi_context, rent)?;
    }


    let mut kol_fee = 0;
    let mut owner_fee = 0;
    if ctx.accounts.nft_state.is_first_buy() {
        let platform_fee = percentage(ctx.accounts.bid_data.amount, 1)?;
        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.treasury.key(),
            platform_fee,
        );
        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.treasury.to_account_info(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;

        let platform_fee = percentage(ctx.accounts.bid_data.amount, 99)?;
        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.lp_wallet.key(),
            platform_fee,
        );
        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.lp_wallet.to_account_info(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;
    } else if ctx.accounts.nft_state.last_price >= ctx.accounts.bid_data.amount {
        let platform_fee = percentage(ctx.accounts.bid_data.amount, 1)?;
        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.treasury.key(),
            platform_fee,
        );
        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.treasury.to_account_info(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;

        let platform_fee = percentage(ctx.accounts.bid_data.amount, 99)?;
        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.nft_owner.key(),
            platform_fee,
        );
        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.nft_owner.to_account_info(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;
    } else {
        let platform_fee = percentage(ctx.accounts.nft_state.last_price, 1)?;
        let Some(profit) = ctx
            .accounts
            .bid_data
            .amount
            .checked_sub(ctx.accounts.nft_state.last_price)
        else {
            msg!(&format!(
                "Subtraction error: profit {} - last price{}",
                ctx.accounts.bid_data.amount, ctx.accounts.nft_state.last_price
            ));
            return Err(MathError::SubError.into());
        };

        let Some(profit) = profit.checked_sub(platform_fee) else {
            msg!(&format!(
                "Subtraction error: {} - {}",
                ctx.accounts.bid_data.amount, platform_fee
            ));
            return Err(MathError::SubError.into());
        };

        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.treasury.key(),
            platform_fee,
        );
        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.treasury.to_account_info(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;

        owner_fee = percentage(ctx.accounts.nft_state.last_price, 99)?;
        let Some(owner_fee) = owner_fee.checked_add(percentage(profit, 50)?) else {
            return Err(MathError::SubError.into());
        };
        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.nft_owner.key(),
            owner_fee,
        );
        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.nft_owner.to_account_info().clone(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;

        kol_fee = percentage(profit, 50)?;
        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.kol.key(),
            kol_fee,
        );

        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.kol.to_account_info().clone(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;
    }

    msg!(
        "Refunding rent {} to {}",
        ctx.accounts.bid_escrow.lamports(),
        ctx.accounts.nft_owner.key()
    );
    if ctx.accounts.bid_escrow.lamports() > 0 {
        msg!(
            "Refunding rent {} to {}",
            ctx.accounts.bid_escrow.lamports(),
            ctx.accounts.nft_owner.key()
        );
        let ix = transfer(
            &ctx.accounts.bid_escrow.key(),
            &ctx.accounts.nft_owner.key(),
            ctx.accounts.bid_escrow.lamports(),
        );
        invoke_signed(
            &ix,
            &[
                ctx.accounts.bid_escrow.to_account_info().clone(),
                ctx.accounts.nft_owner.to_account_info(),
                ctx.accounts.system_program.to_account_info().clone(),
            ],
            &[seeds],
        )?;
    }

    let last_price = ctx.accounts.nft_state.price;
    let _seller = ctx.accounts.nft_state.owner;

    ctx.accounts.nft_state.owner = ctx.accounts.bid_data.authority.key();
    ctx.accounts.nft_state.last_price = last_price;
    let Some(new_price) = ctx.accounts.bid_data.amount.checked_add(percentage(
        ctx.accounts.bid_data.amount,
        ctx.accounts.marketplace_config.next_curve.into(),
    )?) else {
        return Err(PermissionError::EscrowWalletUnauthorized.into());
    };
    ctx.accounts.nft_state.price = new_price;
    ctx.accounts.nft_state.before_editing_price = new_price;
    ctx.accounts.nft_state.locked = 0;
    ctx.accounts.nft_state.edited = 0;

    emit!(NftBidAccepted {
        locked: ctx.accounts.nft_state.locked,
        price: ctx.accounts.nft_state.price,
        last_price,
        seller: ctx.accounts.nft_owner.key(),
        buyer: ctx.accounts.nft_state.owner,
        kol: ctx.accounts.kol.key(),
        nft: ctx.accounts.nft.key(),
        xid: es_wallet.xid,
        kol_profit: kol_fee,
        owner_profit: owner_fee,
    });
    Ok(())
}
