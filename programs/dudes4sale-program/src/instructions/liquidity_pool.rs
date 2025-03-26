use crate::{
    constants::{SEED_LP, SEED_NFT_STATE},
    curve_state::CurveState,
    error::PermissionError,
    events::nft::NftSellLp,
    math,
};
use anchor_lang::{
    prelude::*,
    solana_program::{program::invoke_signed, system_instruction::transfer},
};

#[derive(Accounts)]
pub struct SellToLp<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,
    /// CHECK: checked by us
    pub marketplace_config: AccountInfo<'info>,
    /// CHECK: checked by us
    #[account(
        mut,
        seeds = [SEED_LP, marketplace_config.key().as_ref()],
        bump,
        constraint = curve_state.locked == 0 @ PermissionError::NftLocked,
    )]
    pub lp_wallet: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, nft.key().as_ref()],
        bump,
        constraint = curve_state.locked == 0 @ PermissionError::NftLocked,
    )]
    pub curve_state: Account<'info, CurveState>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn sell_lp(ctx: Context<SellToLp>) -> Result<()> {
    if ctx.accounts.curve_state.starting_price == 0 {
        ctx.accounts.curve_state.starting_price = ctx.accounts.curve_state.last_price;
    }

    let marketplace_config = ctx.accounts.marketplace_config.key();
    let seeds: &[&[u8]] = &[SEED_LP, marketplace_config.as_ref(), &[ctx.bumps.lp_wallet]];

    let selling_price = math::percentage(ctx.accounts.curve_state.starting_price, 99)?;
    let ix = transfer(
        &ctx.accounts.lp_wallet.key(),
        &ctx.accounts.signer.key(),
        selling_price,
    );
    invoke_signed(
        &ix,
        &[
            ctx.accounts.lp_wallet.to_account_info(),
            ctx.accounts.signer.to_account_info(),
            ctx.accounts.system_program.to_account_info().clone(),
        ],
        &[seeds],
    )?;

    //reset curve state
    let last_owner = ctx.accounts.curve_state.owner;
    ctx.accounts.curve_state.before_editing_price = 0;
    ctx.accounts.curve_state.edited = 0;
    ctx.accounts.curve_state.locked = 0;
    ctx.accounts.curve_state.price = ctx.accounts.curve_state.starting_price;
    ctx.accounts.curve_state.last_price = 0;
    ctx.accounts.curve_state.owner = ctx.accounts.lp_wallet.key();

    //emit event
    emit!(NftSellLp {
        nft: ctx.accounts.nft.key(),
        price: ctx.accounts.curve_state.price,
        last_price: ctx.accounts.curve_state.last_price,
        locked: ctx.accounts.curve_state.locked,
        owner: ctx.accounts.curve_state.owner,
        starting_price: ctx.accounts.curve_state.starting_price,
        last_owner,
        xid: ctx.accounts.curve_state.kol,
    });
    Ok(())
}
