use anchor_lang::prelude::*;

#[error_code]
pub enum PermissionError {
    #[msg("Not enough minter slots")]
    NoSlotLeft,
    #[msg("Not have permission")]
    NotHavePermission,
    #[msg("Nft already locked")]
    NftLocked,
    #[msg("Nft already unlocked")]
    NftUnlocked,
    #[msg("Escrow Wallet Unanthorized")]
    EscrowWalletUnauthorized,
    #[msg("Escrow Wallet Verified")]
    EscrowWalletVerified,
    #[msg("Bid Unanthorized")]
    BidUnauthorized,
    #[msg("Bid Expired")]
    BidExpired,
    #[msg("Bid Invalid Price")]
    BidInvalidPrice,
}
