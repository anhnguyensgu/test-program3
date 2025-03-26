use crate::{
    constants::SEED_NFT_STATE,
    curve_state::CurveState,
    error::PermissionError,
    events::nft::{NftEditedPrice, NftRevertedPrice},
};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct EditPrice<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,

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

pub fn edit_price(ctx: Context<EditPrice>, new_price: u64) -> Result<()> {
    require!(
        ctx.accounts.signer.key() == ctx.accounts.curve_state.owner,
        PermissionError::NotHavePermission,
    );
    require!(
        new_price < ctx.accounts.curve_state.price,
        PermissionError::NftInvalidPrice
    );
    require!(new_price > 0, PermissionError::NftInvalidPrice);
    if ctx.accounts.curve_state.edited == 0 {
        ctx.accounts.curve_state.before_editing_price = ctx.accounts.curve_state.price;
        ctx.accounts.curve_state.edited = 1;
    }
    ctx.accounts.curve_state.price = new_price;

    //emit event
    emit!(NftEditedPrice {
        nft: ctx.accounts.nft.key(),
        price: new_price,
        last_price: ctx.accounts.curve_state.last_price,
        before_editing_price: ctx.accounts.curve_state.before_editing_price,
        owner: ctx.accounts.curve_state.owner,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct RevertPrice<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, nft.key().as_ref()],
        bump,
        constraint = curve_state.locked == 0 @ PermissionError::NftLocked,
        constraint = curve_state.edited == 1 @ PermissionError::NoEdit
    )]
    pub curve_state: Account<'info, CurveState>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn revert_price(ctx: Context<RevertPrice>) -> Result<()> {
    require!(
        ctx.accounts.signer.key() == ctx.accounts.curve_state.owner,
        PermissionError::NotHavePermission,
    );
    ctx.accounts.curve_state.price = ctx.accounts.curve_state.before_editing_price;
    ctx.accounts.curve_state.edited = 0;

    //emit event
    emit!(NftRevertedPrice {
        nft: ctx.accounts.nft.key(),
        price: ctx.accounts.curve_state.price,
        last_price: ctx.accounts.curve_state.last_price,
        owner: ctx.accounts.curve_state.owner,
    });
    Ok(())
}
