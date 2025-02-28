use anchor_lang::prelude::*;

#[event]
pub struct EscrowWalletClaim {
    pub temp_authority: Pubkey,
    pub wallet: Pubkey,
    pub xid: u64,
    pub amount: u64,
}
