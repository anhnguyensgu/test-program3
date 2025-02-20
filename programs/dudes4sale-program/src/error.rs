use anchor_lang::prelude::*;

#[error_code]
pub enum PermissionError {
    #[msg("Not enough minter slots")]
    NoSlotLeft,
    #[msg("Not have permission")]
    NotHavePermission,
    #[msg("Nft locked")]
    NftLocked,
    #[msg("Escrow Wallet Unanthorized")]
    EscrowWalletUnauthorized,
    #[msg("Escrow Wallet Verified")]
    EscrowWalletVerified,
}
