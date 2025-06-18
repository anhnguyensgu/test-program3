#![allow(unexpected_cfgs)]
pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod math;
pub mod states;

use anchor_lang::prelude::*;
use instructions::*;
use states::*;

// declare_id!("4VHJeiDQ9SM6JuHFSr99YB5u5zBtfWybeX7e8jqqiVGA");
// declare_id!("148cUpoe8XQ2tasMmd3R5eSnGSvX9iNqDJgyAv5XKdSX");
declare_id!("8au5YaoCNocPT1tDiqFdm81mmk1WH9mGjknK3RSZFSJ1");
// declare_id!("5phLssVpj4AKu86bp6LsNJD1coQAeuo7q6cpTKBrKjJM");

#[program]
pub mod dudes4sale {
    use crate::instructions::{accept_bid::AcceptBid, cancel_bid::CancelBid};

    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        lock_curve_fee: u8,
        kol_share: u8,
        platform_share: u8,
        owner_share: u8,
        next_curve: u8,
        lock_duration: u32,
        bid_duration: u32,
    ) -> Result<()> {
        instructions::initialize(
            ctx,
            lock_curve_fee,
            kol_share,
            platform_share,
            owner_share,
            next_curve,
            lock_duration,
            bid_duration
        )
    }

    pub fn edit_config(
        ctx: Context<EditConfig>,
        lock_curve_fee: u8,
        kol_share: u8,
        platform_share: u8,
        owner_share: u8,
        next_curve: u8,
        lock_duration: u32,
        bid_duration: u32,
    ) -> Result<()> {
        instructions::edit_config(
            ctx,
            lock_curve_fee,
            kol_share,
            platform_share,
            owner_share,
            next_curve,
            lock_duration,
            bid_duration,
        )
    }

    pub fn delegate_minter(ctx: Context<DelegateMinter>, minter: Pubkey, index: u8) -> Result<()> {
        instructions::delegate_minter(ctx, minter, index)
    }

    pub fn mint_nft(
        ctx: Context<MintNft>,
        nft_name: String,
        nft_symbol: String,
        nft_uri: String,
        price: u64,
        kol_xid: u64,
    ) -> Result<()> {
        instructions::mint_nft(ctx, nft_name, nft_symbol, nft_uri, price, kol_xid)
    }

    pub fn buy(ctx: Context<BuyNft>, xid: u64) -> Result<()> {
        instructions::buy_nft(ctx, xid)
    }

    pub fn make_bid(ctx: Context<MakeBid>, amount: u64, expiry: i64) -> Result<()> {
        instructions::make_bid(ctx, amount, expiry)
    }

    pub fn accept_bid(ctx: Context<AcceptBid>, xid: u64) -> Result<()> {
        instructions::accept_bid(ctx, xid)
    }

    pub fn cancel_bid(ctx: Context<CancelBid>) -> Result<()> {
        instructions::cancel_bid(ctx)
    }

    pub fn initialize_escrow_wallet(
        ctx: Context<InitializeEscrowWallet>,
        kol_xid: u64,
    ) -> Result<()> {
        instructions::initialize_escrow_wallet(ctx, kol_xid)
    }

    pub fn withdraw_escrow_wallet(ctx: Context<WithdrawEscrowWallet>, kol_xid: u64) -> Result<()> {
        instructions::withdraw_escrow_wallet(ctx, kol_xid)
    }

    pub fn lock_curve(ctx: Context<LockCurve>) -> Result<()> {
        instructions::lock_curve(ctx)
    }

    pub fn unlock_curve(ctx: Context<UnlockCurve>) -> Result<()> {
        instructions::unlock_curve(ctx)
    }

    pub fn edit_price(ctx: Context<EditPrice>, new_price: u64) -> Result<()> {
        instructions::edit_price(ctx, new_price)
    }

    pub fn revert_price(ctx: Context<RevertPrice>) -> Result<()> {
        instructions::revert_price(ctx)
    }

    pub fn edit_price_by_admin(ctx: Context<EditPriceByAdmin>, new_price: u64) -> Result<()> {
        instructions::edit_price_by_admin(ctx, new_price)
    }

    pub fn sell_lp(ctx: Context<SellToLp>) -> Result<()> {
        instructions::sell_lp(ctx)
    }
}
