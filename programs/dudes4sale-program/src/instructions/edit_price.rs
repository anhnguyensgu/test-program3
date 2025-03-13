use crate::{
    constants::SEED_NFT_STATE, curve_state::CurveState, error::PermissionError,
    events::nft::NftEditedPrice, PlatformConfig,
};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct EditPrice<'info> {
    #[account(mut, address = curve_state.owner)]
    pub signer: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, nft.key().as_ref()],
        bump,
        constraint = curve_state.locked == 0 @ PermissionError::NftLocked
    )]
    pub curve_state: Account<'info, CurveState>,

    #[account(
        mut,
        address = marketplace_config.treasury
    )]
    pub treasury: SystemAccount<'info>,

    pub marketplace_config: Box<Account<'info, PlatformConfig>>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn edit_price(ctx: Context<EditPrice>, new_price: u64) -> Result<()> {
    require!(
        new_price < ctx.accounts.curve_state.price,
        PermissionError::NftInvalidPrice
    );
    require!(new_price > 0, PermissionError::NftInvalidPrice);
    ctx.accounts.curve_state.price = new_price;
    ctx.accounts.curve_state.last_price = ctx.accounts.curve_state.price;

    //emit event
    emit!(NftEditedPrice {
        nft: ctx.accounts.nft.key(),
        price: new_price,
        last_price: ctx.accounts.curve_state.last_price,
    });
    Ok(())
}
