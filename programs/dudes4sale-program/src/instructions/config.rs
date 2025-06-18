use anchor_lang::prelude::*;

use crate::{constants::SEED_CONFIG, error, PlatformConfig};

pub fn initialize(
    ctx: Context<Initialize>,
    lock_curve_fee: u8,
    kol_share: u8,
    platform_share: u8,
    owner_share: u8,
    next_curve: u8,
    lock_duration: u32,
    bid_duration: u32,
) -> Result<()> {
    ctx.accounts.platform_config.lock_curve_fee = lock_curve_fee;
    ctx.accounts.platform_config.treasury = ctx.accounts.treasury.key();
    ctx.accounts.platform_config.kol_share = kol_share;
    ctx.accounts.platform_config.platform_share = platform_share;
    ctx.accounts.platform_config.owner_share = owner_share;
    ctx.accounts.platform_config.next_curve = next_curve;
    ctx.accounts.platform_config.lock_duration = lock_duration;
    ctx.accounts.platform_config.bid_duration = bid_duration;

    Ok(())
}

pub fn delegate_minter(ctx: Context<DelegateMinter>, minter: Pubkey, index: u8) -> Result<()> {
    let duplicate_index = ctx.accounts.platform_config.minters.iter().position(|a| a == &minter);
    if duplicate_index.is_some() {
        return Err(error::PermissionError::AlreadyHaveMinter.into());
    }

    if index >= ctx.accounts.platform_config.minters.len() as u8 {
        return Err(error::PermissionError::NoSlotLeft.into());
    }
    ctx.accounts.platform_config.minters[index as usize] = minter;
    Ok(())
}


pub fn edit_config(ctx: Context<EditConfig>, 
    lock_curve_fee: u8,
    kol_share: u8,
    platform_share: u8,
    owner_share: u8,
    next_curve: u8,
    lock_duration: u32,
    bid_duration: u32,
) -> Result<()> {
    ctx.accounts.platform_config.lock_curve_fee = lock_curve_fee;
    ctx.accounts.platform_config.treasury = ctx.accounts.treasury.key();
    ctx.accounts.platform_config.kol_share = kol_share;
    ctx.accounts.platform_config.platform_share = platform_share;
    ctx.accounts.platform_config.owner_share = owner_share;
    ctx.accounts.platform_config.next_curve = next_curve;
    ctx.accounts.platform_config.lock_duration = lock_duration;
    ctx.accounts.platform_config.bid_duration = bid_duration;
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = signer, space = PlatformConfig::LEN, seeds = [SEED_CONFIG], bump)]
    pub platform_config: Account<'info, PlatformConfig>,
    ///CHECK: should create before init
    pub treasury: SystemAccount<'info>,

    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(constraint = program_data.upgrade_authority_address == Some(signer.key())@error::PermissionError::NotHavePermission)]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct InitializeLiquidity<'info> {
    ///CHECK: should create before init
    #[account()]
    pub platform_config: AccountInfo<'info>,

    ///CHECK: should create before init
    #[account(
        mut, 
        seeds = [b"liquidity_pool", platform_config.key().as_ref(), b"friend"],
        bump
    )]
    pub liquidity_pool: AccountInfo<'info>,

    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(constraint = program_data.upgrade_authority_address == Some(signer.key())@error::PermissionError::NotHavePermission)]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct DelegateMinter<'info> {
    #[account(mut, seeds = [SEED_CONFIG], bump)]
    pub platform_config: Account<'info, PlatformConfig>,

    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(constraint = program_data.upgrade_authority_address == Some(signer.key())@error::PermissionError::NotHavePermission)]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}


#[derive(Accounts)]
pub struct EditConfig<'info> {
    #[account(mut, seeds = [SEED_CONFIG], bump)]
    pub platform_config: Account<'info, PlatformConfig>,

    ///CHECK: should create before init
    pub treasury: SystemAccount<'info>,

    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(constraint = program_data.upgrade_authority_address == Some(signer.key())@error::PermissionError::NotHavePermission)]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}
