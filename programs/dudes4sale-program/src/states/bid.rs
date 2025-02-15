use anchor_lang::prelude::*;

#[account]
pub struct BidData {
    /// PDA bump
    pub bump: u8,

    /// amount in lamports asset is being listed for
    pub amount: u64,

    /// asset owner
    pub authority: Pubkey,

    /// unix timestamp listing expires
    pub expiry_ts: u64,

    ///  Unused reserved byte space for additive future changes.
    pub _reserved: [u8; 128],
}

impl BidData {
    pub const LEN: usize = 8 // anchor discriminator 
    + 1 // bump 
    + 8 // amount 
    + 32 // authority address
    + 8 // expiry timestamp 
    + 128; // reserved
}
