use crate::{
    constants::{SEED_BID_DATA, SEED_BID_ESCROW, SEED_CONFIG, SEED_NFT_STATE},
    error::PermissionError,
    events::bid::NftBidCreated,
    states::{bid::BidData, curve_state::CurveState},
    PlatformConfig,
};
use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

#[derive(Accounts)]
pub struct MakeBid<'info> {
    #[account(mut)]
    pub bidder: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, nft.key().as_ref()],
        bump,
    )]
    pub nft_state: Box<Account<'info, CurveState>>,

    #[account(
        init,
        payer = bidder,
        space = BidData::LEN,
        seeds = [SEED_BID_DATA, nft.key().as_ref(), bidder.key().as_ref()],
        bump
    )]
    pub bid_data: Account<'info, BidData>,

    /// CHECK: checked by us
    #[account(
        mut,
        seeds = [SEED_BID_DATA, nft.key().as_ref(), bidder.key().as_ref(),SEED_BID_ESCROW],
        bump
    )]
    pub bid_escrow: AccountInfo<'info>,

    #[account(
        mut,
        address = marketplace_config.treasury
    )]
    pub treasury: SystemAccount<'info>,

    #[account(seeds = [SEED_CONFIG], bump)]
    pub marketplace_config: Box<Account<'info, PlatformConfig>>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn make_bid(ctx: Context<MakeBid>, amount: u64, expiry: i64) -> Result<()> {
    if !ctx.accounts.nft_state.is_locked() {
        return Err(PermissionError::NftUnlocked.into());
    }

    require!(
        ctx.accounts.nft_state.price < amount,
        PermissionError::BidInvalidPrice
    );

    //check valid wallet
    let bid_data = &mut ctx.accounts.bid_data;
    bid_data.authority = ctx.accounts.bidder.key();
    bid_data.bump = ctx.bumps.bid_data;
    bid_data.amount = amount;
    bid_data.expiry = expiry;

    //deposit to wallet to lock sol
    let cpi_accounts = Transfer {
        from: ctx.accounts.bidder.to_account_info(),
        to: ctx.accounts.bid_escrow.to_account_info(),
    };
    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);

    let rent_exempt_balance = Rent::get()?.minimum_balance(0);
    transfer(cpi_context, amount + rent_exempt_balance)?;
    // // //deposit to wallet to lock sol
    // // let cpi_accounts = Transfer {
    // //     from: ctx.accounts.bidder.to_account_info(),
    // //     to: ctx.accounts.bid_escrow.to_account_info(),
    // // };
    // // let cpi_program = ctx.accounts.system_program.to_account_info();
    // // let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    // // transfer(cpi_context, amount)?;
    // let transfer_instruction = solana_program::system_instruction::transfer(
    //     &ctx.accounts.bidder.key(),
    //     &ctx.accounts.bid_escrow.key(),
    //     amount + rent_exempt_balance,
    // );

    msg!(
        "rent_exempt_balance: {} amount {}",
        rent_exempt_balance,
        amount
    );
    // let nft_info = ctx.accounts.nft.to_account_info().key();
    // let auth = ctx.accounts.bidder.key();
    // let seeds: &[&[u8]] = &[
    //     SEED_BID_DATA,
    //     nft_info.as_ref(),
    //     auth.as_ref(),
    //     SEED_BID_ESCROW,
    //     &[ctx.bumps.bid_escrow],
    // ];
    // solana_program::program::invoke_signed(
    //     &transfer_instruction,
    //     &[
    //         ctx.accounts.bidder.to_account_info(),
    //         ctx.accounts.bid_escrow.to_account_info(),
    //         ctx.accounts.system_program.to_account_info(),
    //     ],
    //     &[seeds],
    // )?;

    emit!(NftBidCreated {
        price: amount,
        seller: ctx.accounts.nft_state.owner.key(),
        buyer: ctx.accounts.bidder.key(),
        nft: ctx.accounts.nft.key(),
        expiry,
    });

    Ok(())
}
