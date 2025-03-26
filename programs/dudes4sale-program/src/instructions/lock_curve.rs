use crate::{
    constants::SEED_NFT_STATE, curve_state::CurveState, error, events::nft::NftLocked, math,
    PlatformConfig,
};
use anchor_lang::{
    prelude::*,
    solana_program::sysvar::clock,
    system_program::{transfer, Transfer},
};

#[derive(Accounts)]
pub struct LockCurve<'info> {
    #[account(mut, address = curve_state.owner)]
    pub signer: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, nft.key().as_ref()],
        bump,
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

pub fn lock_curve(ctx: Context<LockCurve>) -> Result<()> {
    //update locked state
    if ctx.accounts.curve_state.locked == 1 {
        return Err(error::PermissionError::NftLocked.into());
    }

    let expiry = clock::Clock::get()?.unix_timestamp + 86400 * 2;
    ctx.accounts.curve_state.locked = 1;
    ctx.accounts.curve_state.expiry = expiry;

    //transfer sol as lock fee
    let amount = math::percentage(
        ctx.accounts.curve_state.price,
        ctx.accounts.marketplace_config.lock_curve_fee.into(),
    )?;

    let cpi_accounts = Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: ctx.accounts.treasury.to_account_info(),
    };

    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    transfer(cpi_context, amount)?;
    emit!(NftLocked {
        locked: 1,
        nft: ctx.accounts.nft.key(),
        expiry
    });
    Ok(())
}

#[derive(Accounts)]
pub struct UnlockCurve<'info> {
    #[account(mut, address = curve_state.owner)]
    pub signer: Signer<'info>,
    /// CHECK: checked by us
    #[account(mut)]
    pub nft: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_NFT_STATE, nft.key().as_ref()],
        bump,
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

pub fn unlock_curve(ctx: Context<UnlockCurve>) -> Result<()> {
    update_lock_state(ctx, 0, 0)
}

fn update_lock_state(ctx: Context<UnlockCurve>, locked: u8, expiry: i64) -> Result<()> {
    //update locked state
    if ctx.accounts.curve_state.locked == locked {
        return match locked {
            1 => Err(error::PermissionError::NftLocked.into()),
            _ => Err(error::PermissionError::NftLocked.into())
        };
    }

    ctx.accounts.curve_state.locked = locked;
    ctx.accounts.curve_state.expiry = expiry;

    //transfer sol as lock fee
    let amount = math::percentage(
        ctx.accounts.curve_state.price,
        ctx.accounts.marketplace_config.lock_curve_fee.into(),
    )?;

    let cpi_accounts = Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: ctx.accounts.treasury.to_account_info(),
    };

    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    transfer(cpi_context, amount)?;
    emit!(NftLocked {
        locked,
        nft: ctx.accounts.nft.key(),
        expiry
    });
    Ok(())

}
