use anchor_lang::prelude::*;

#[event]
pub struct NftMinted {
    pub locked: u8,
    pub price: u64,
    pub owner: Pubkey,
    pub kol: Pubkey,
    pub nft: Pubkey,
    pub xid: u64,
}

#[event]
pub struct NftBought {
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
pub struct NftLocked {
    pub locked: u8,
    pub nft: Pubkey,
    pub expiry: i64,
}

#[event]
pub struct NftEditedPrice {
    pub nft: Pubkey,
    pub price: u64,
    pub last_price: u64,
    pub before_editing_price: u64,
    pub owner: Pubkey,
}

#[event]
pub struct NftRevertedPrice {
    pub nft: Pubkey,
    pub price: u64,
    pub last_price: u64,
    pub owner: Pubkey,
}

#[event]
pub struct NftSellLp {
    pub locked: u8,
    pub price: u64,
    pub last_price: u64,
    pub owner: Pubkey,
    pub nft: Pubkey,
    pub starting_price: u64,
    pub last_owner: Pubkey,
    pub xid: u64,
}


#[event]
pub struct NftChangedByAdmin {
    pub locked: u8,
    pub price: u64,
    pub nft: Pubkey,
    pub xid: u64,
}
