use anchor_lang::prelude::*;

#[account(zero_copy)]
#[repr(C)]
pub struct EscrowAccount {
    /// Twitter ID (as a u64).
    pub xid: u64,
    /// The current authority controlling the escrow.
    pub authority: Pubkey,
    /// Once claimed, this stores the user’s wallet.
    pub linked_wallet: Pubkey,
    pub verified: u8,
    pub _padding_verified: [u8; 7],
    //pub ulid: [u8; 16],
    //pub _padding: [u8; 32],
}

impl EscrowAccount {
    pub const LEN: usize = 8 + 8 + 32 + 32 + 8 + 16 + 32;
}
