use crate::{
    constants::{SEED_ESCROW_WALLET, SEED_ESCROW_WALLET_AUTHORITY},
    error::PermissionError,
    events::escrow_wallet::EscrowWalletClaim,
    states::esrow_wallet::EscrowAccount,
};
use anchor_lang::{
    prelude::*,
    solana_program::{program::invoke_signed, system_instruction::transfer},
    system_program,
};

#[derive(Accounts)]
#[instruction(kol_xid: i64)]
pub struct InitializeEscrowWallet<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init_if_needed,
        payer = signer,
        space = EscrowAccount::LEN,
        seeds = [SEED_ESCROW_WALLET, &kol_xid.to_le_bytes()],
        bump,
    )]
    pub es_wallet: AccountLoader<'info, EscrowAccount>,

    ///CHECK PDA
    #[account(
        mut,
        seeds = [SEED_ESCROW_WALLET, &kol_xid.to_le_bytes(), SEED_ESCROW_WALLET_AUTHORITY],
        bump,
    )]
    pub temp_authority: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn initialize_escrow_wallet(ctx: Context<InitializeEscrowWallet>, kol_xid: u64) -> Result<()> {
    let rent_exempt_balance = Rent::get()?.minimum_balance(ctx.accounts.temp_authority.to_account_info().data_len());
    msg!(
        "rent_exempt_balance escrow: {} amount {}",
        ctx.accounts.temp_authority.key(),
        rent_exempt_balance,
    );

    let cpi_accounts = system_program::Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: ctx.accounts.temp_authority.to_account_info(),
    };
    let cpi_program = ctx.accounts.system_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    system_program::transfer(cpi_context, rent_exempt_balance)?;

    let wallet = &mut ctx.accounts.es_wallet.load_init()?;
    wallet.xid = kol_xid;
    wallet.authority = ctx.accounts.temp_authority.key();
    wallet.linked_wallet = ctx.accounts.temp_authority.key();
    wallet.verified = 0;
    Ok(())
}

#[derive(Accounts)]
#[instruction(kol_xid: i64)]
pub struct WithdrawEscrowWallet<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_ESCROW_WALLET, &kol_xid.to_le_bytes()],
        bump,
    )]
    pub es_wallet: AccountLoader<'info, EscrowAccount>,

    ///CHECK PDA
    #[account(
        mut,
        seeds = [SEED_ESCROW_WALLET, &kol_xid.to_le_bytes(), SEED_ESCROW_WALLET_AUTHORITY],
        bump,
    )]
    pub temp_authority: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn withdraw_escrow_wallet(ctx: Context<WithdrawEscrowWallet>, kol_xid: u64) -> Result<()> {
    let wallet = &mut ctx.accounts.es_wallet.load_mut()?;
    if wallet.verified == 1 {
        return Err(PermissionError::EscrowWalletVerified.into());
    }
    //if wallet.ulid != ulid.as_bytes() {
    //    return Err(PermissionError::EscrowWalletVerified.into());
    //}
    let escrow_lamports = **ctx.accounts.temp_authority.lamports.borrow();
    let ix = transfer(
        &ctx.accounts.temp_authority.key(),
        &ctx.accounts.signer.key(),
        escrow_lamports,
    );
    let seeds: &[&[u8]] = &[
        SEED_ESCROW_WALLET,
        &kol_xid.to_le_bytes(),
        SEED_ESCROW_WALLET_AUTHORITY,
        &[ctx.bumps.temp_authority],
    ];
    invoke_signed(
        &ix,
        &[
            ctx.accounts.temp_authority.to_account_info().clone(),
            ctx.accounts.signer.to_account_info().clone(),
            ctx.accounts.system_program.to_account_info().clone(),
        ],
        &[seeds],
    )?;

    wallet.xid = kol_xid;
    wallet.linked_wallet = ctx.accounts.signer.key();
    wallet.verified = 1;
    emit!(EscrowWalletClaim {
        temp_authority: ctx.accounts.temp_authority.key(),
        wallet: ctx.accounts.signer.key(),
        xid: kol_xid,
        amount: escrow_lamports,
    });
    Ok(())
}
