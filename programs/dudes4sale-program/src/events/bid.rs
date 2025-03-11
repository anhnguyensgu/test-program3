use anchor_lang::prelude::*;

#[event]
pub struct NftBidAccepted {
    pub locked: u8,
    pub price: u64,
    pub last_price: u64,
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub kol: Pubkey,
    pub nft: Pubkey,
    pub xid: u64,
    pub kol_profit: u64,
    pub owner_profit: u64,
}

#[event]
pub struct NftBidCreated {
    pub price: u64,
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub nft: Pubkey,
    pub expiry: i64,
}

#[event]
pub struct NftBidCancel {
    pub buyer: Pubkey,
    pub nft: Pubkey,
}

