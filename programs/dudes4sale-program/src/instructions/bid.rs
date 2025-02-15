use anchor_lang::{
    prelude::*, system_program::{transfer, Transfer},
};
use crate::{constants::SEED_BID_DATA, states::bid::BidData,  PlatformConfig};

#[derive(Accounts)]
pub struct MakeBid<'info> {
    #[account(mut)]
    pub bidder: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,

    #[account(
        init,
        payer = bidder,
        space = BidData::LEN,
        seeds = [SEED_BID_DATA, nft.key().as_ref(), bidder.key().as_ref()],
        bump
    )]
    pub bid_data: Account<'info, BidData>,

    #[account(
        mut,
        address = marketplace_config.treasury
    )]
    pub treasury: SystemAccount<'info>,
    pub marketplace_config: Box<Account<'info, PlatformConfig>>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn make_bid(ctx: Context<MakeBid>, amount: u64, expiry: u64) -> Result<()> {
    //validate input
    //check valid wallet
    let bid_data = &mut ctx.accounts.bid_data;
    bid_data.bump = ctx.bumps.bid_data;
    bid_data.amount = amount;
    bid_data.expiry_ts = expiry;

    //deposit to wallet to lock sol
    let cpi_accounts = Transfer {
        from: ctx.accounts.bidder.to_account_info(),
        to: ctx.accounts.treasury.to_account_info(),
    };
    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    transfer(cpi_context, amount)?;

    Ok(())
}
