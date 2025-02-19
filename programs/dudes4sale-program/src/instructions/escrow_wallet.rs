use crate::{constants::{SEED_ESCROW_WALLET, SEED_ESCROW_WALLET_AUTHORITY}, states::esrow_wallet::EscrowAccount};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(kol_xid: i64)]
pub struct InitializeEscrowWallet<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = EscrowAccount::LEN,
        seeds = [SEED_ESCROW_WALLET, &kol_xid.to_le_bytes()],
        bump,
    )]
    pub es_wallet: AccountLoader<'info, EscrowAccount>,

    ///CHECK PDA 
    #[account(
        seeds = [SEED_ESCROW_WALLET, &kol_xid.to_le_bytes(), SEED_ESCROW_WALLET_AUTHORITY],
        bump,
    )]
    pub temp_authority: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn initialize_escrow_wallet(ctx: Context<InitializeEscrowWallet>, kol_xid: u64) -> Result<()> {
    let wallet = &mut ctx.accounts.es_wallet.load_init()?;
    wallet.xid = kol_xid;
    wallet.authority = ctx.accounts.temp_authority.key();
    wallet.linked_wallet = ctx.accounts.temp_authority.key();
    wallet.verified = 0;
    Ok(())
}
