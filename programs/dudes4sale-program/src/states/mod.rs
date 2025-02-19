pub mod bid;
pub mod curve_state;
pub mod wallet;
pub mod esrow_wallet;

use anchor_lang::prelude::*;

#[account]
pub struct PlatformConfig {
    pub lock_curve_fee: u8,
    pub treasury: Pubkey,
    pub kol_share: u8,
    pub platform_share: u8,
    pub owner_share: u8,
    pub next_curve: u8,

    pub minters: [Pubkey; 4],
    pub minter_last_id: u8,
    pub _reserved: [u8; 32],
}

impl PlatformConfig {
    pub const LEN: usize = 8 // discriminator
    + 1  // wallet bump
    + 32  // wallet bump
    + 4  // wallet bump
    + (32 * 4)  // minters bump
    + 1  // minters bump
    + 32; // reserved space
}
