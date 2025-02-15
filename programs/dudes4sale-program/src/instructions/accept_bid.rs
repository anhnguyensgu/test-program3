//use anchor_lang::{prelude::*, system_program::{transfer, Transfer}};
//use anchor_spl::{
//    associated_token::AssociatedToken,
//    metadata::{
//        create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
//        CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata,
//    },
//    token::{mint_to, Mint, MintTo, Token, TokenAccount},
//};
//
//use crate::{constants::SEED_BID_DATA, states::bid::BidData};
//
//#[derive(Accounts)]
//pub struct AcceptBid<'info> {
//    #[account(mut)]
//    pub bidder: Signer<'info>,
//    /// CHECK: checked by us
//    #[account(mut)]
//    pub nft: AccountInfo<'info>,
//    /// CHECK: should check whitelist wallet
//    #[account(mut)]
//    pub bidder_escrow_wallet: AccountInfo<'info>,
//
//    #[account(
//        seeds = [SEED_BID_DATA, nft.key().as_ref(), bidder.key().as_ref()],
//        bump
//    )]
//    pub bid_data: Account<'info, BidData>,
//
//    pub system_program: Program<'info, System>,
//    pub rent: Sysvar<'info, Rent>,
//}
//
//pub fn accept_bid(ctx:Context<AcceptBid>) -> Result<()>{
//    //transfer from bid
//    let amount = ctx.accounts.bid_data.amount;
//    let cpi_accounts = Transfer {
//        from: ctx.accounts.bidder.to_account_info(),
//        to: ctx.accounts.bidder_escrow_wallet.to_account_info(),
//    };
//    let cpi_program = ctx.accounts.system_program.to_account_info();
//    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
//    transfer(cpi_context, amount)?;
//    //delete bid
//    //transfer nft
//    Ok(())
//}
