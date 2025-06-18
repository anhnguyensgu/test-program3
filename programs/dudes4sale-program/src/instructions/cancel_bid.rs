use anchor_lang::{
    prelude::*,
    solana_program::{program::invoke_signed, system_instruction::transfer},
};

use crate::{
    constants::{SEED_BID_DATA, SEED_BID_ESCROW},
    error::PermissionError,
    events::bid::NftBidCancel,
    states::{bid::BidData, PlatformConfig},
};

#[derive(Accounts)]
pub struct CancelBid<'info> {
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub bidder: Signer<'info>,

    #[account(
        mut,
        close = bidder,
        seeds = [SEED_BID_DATA, nft.key().as_ref(), bidder.key().as_ref()],
        bump,
        constraint = bid_data.authority == bidder.key() @ PermissionError::BidUnauthorized
    )]
    pub bid_data: Account<'info, BidData>,

    /// CHECK: checked by us
    #[account(
        mut,
        seeds = [SEED_BID_DATA, nft.key().as_ref(), bidder.key().as_ref(), SEED_BID_ESCROW],
        bump
    )]
    pub bid_escrow: AccountInfo<'info>,

    #[account(
        mut,
        address = marketplace_config.treasury
    )]
    pub treasury: SystemAccount<'info>,

    #[account(mut)]
    pub marketplace_config: Box<Account<'info, PlatformConfig>>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn cancel_bid(ctx: Context<CancelBid>) -> Result<()> {
    let nft_info = ctx.accounts.nft.to_account_info().key();
    let auth = ctx.accounts.bidder.key();

    let seeds: &[&[u8]] = &[
        SEED_BID_DATA,
        nft_info.as_ref(),
        auth.as_ref(),
        SEED_BID_ESCROW,
        &[ctx.bumps.bid_escrow],
    ];

    let ix = transfer(
        &ctx.accounts.bid_escrow.key(),
        &ctx.accounts.bidder.key(),
        ctx.accounts.bid_escrow.lamports(),
    );

    invoke_signed(
        &ix,
        &[
            ctx.accounts.bid_escrow.to_account_info().clone(),
            ctx.accounts.bidder.to_account_info(),
            ctx.accounts.system_program.to_account_info().clone(),
        ],
        &[seeds],
    )?;

    emit!(NftBidCancel {
        buyer: ctx.accounts.bidder.key(),
        nft: ctx.accounts.nft.key(),
    });

    Ok(())
}
