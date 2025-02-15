use anchor_lang::prelude::*;

#[account]
pub struct CurveState {
    pub locked: u8,
    pub price: u64,
    pub last_price: u64,
    pub owner: Pubkey,
    pub kol: Pubkey,
    pub _reserved: [u8; 32],
}

impl CurveState {
    pub const LEN: usize = 8 // discriminator
    + 1  // locked
    + 8  // price
    + 8  // last_price
    + 32 // reserved space
    + 32 // reserved space
    + 32 // reserved space
    + 32; // reserved space

    pub fn new(locked: u8, authority: Pubkey, price: u64, kol: Pubkey) -> Self {
        Self {
            locked,
            owner: authority,
            _reserved: [0; 32],
            price,
            kol,
            last_price: 0,
        }
    }

    pub fn is_first_buy(&self) -> bool {
        self.last_price == 0
    }
}
