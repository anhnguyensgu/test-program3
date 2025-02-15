use anchor_lang::prelude::*;

#[event]
pub struct MinterAssigned {
    pub minter: Pubkey,
    pub timestamp: u64
}

