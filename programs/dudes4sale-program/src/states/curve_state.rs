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
    pub before_editing_price: u64,
    pub edited: u8,
    pub _reserved: [u8; 15],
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
        let now = Clock::get().unwrap().unix_timestamp;
        self.locked == 1 && self.expiry > now
    }

    pub fn is_first_buy(&self) -> bool {
        self.last_price == 0
    }
}
