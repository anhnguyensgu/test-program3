use anchor_lang::prelude::*;

#[account]
pub struct CurveState {
    pub locked: u8,
    pub price: u64,
    pub last_price: u64,
    pub owner: Pubkey,
    pub kol: u64,
    pub expiry: i64,
    pub starting_price: u64,
    pub _reserved: [u8; 24],
}

impl CurveState {
    pub const LEN: usize = 8 // discriminator
    + 1  // locked
    + 8  // price
    + 8  // last_price
    + 32 // owner space
    + 32 // reserved space
    + 32 // reserved space
    + 32; // reserved space

    pub fn is_locked(&self) -> bool {
        self.locked == 1
    }
}
