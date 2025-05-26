use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
        CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata,
    },
    token::{mint_to, Mint, MintTo, Token, TokenAccount},
};

use crate::{constants::SEED_CONFIG, states::esrow_wallet::EscrowAccount};
use crate::{
    constants::{SEED_ESCROW_WALLET, SEED_NFT_STATE},
    curve_state::CurveState,
    error,
    events::nft::NftMinted,
    PlatformConfig,
};

#[derive(Accounts)]
#[instruction(kol_xid: u64)]
pub struct MintNft<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    /// CHECK: Validate address by deriving pda
    #[account(
        mut,
        seeds = [b"metadata", tokenmeta_program.key().as_ref(), mint.key().as_ref()],
        bump,
        seeds::program = tokenmeta_program.key(),
    )]
    pub metadata_account: UncheckedAccount<'info>,

    /// CHECK: Validate address by deriving pda
    #[account(
        mut,
        seeds = [b"metadata", tokenmeta_program.key().as_ref(), mint.key().as_ref(), b"edition"],
        bump,
        seeds::program = tokenmeta_program.key(),
    )]
    pub edition_account: UncheckedAccount<'info>,

    #[account(
        init,
        payer = signer,
        mint::decimals = 0,
        mint::authority = signer.key(),
        mint::freeze_authority = signer.key(),
    )]
    pub mint: Box<Account<'info, Mint>>,

    #[account(
        init,
        payer = signer,
        space = CurveState::LEN,
        seeds = [SEED_NFT_STATE, mint.key().as_ref()],
        bump,
    )]
    pub nft_state: Account<'info, CurveState>,

    #[account(
        seeds = [SEED_ESCROW_WALLET, &es_wallet.load()?.xid.to_le_bytes()],
        bump,
    )]
    pub es_wallet: AccountLoader<'info, EscrowAccount>,

    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = mint,
        associated_token::authority = nft_state,
    )]
    pub nft_wallet: Box<Account<'info, TokenAccount>>, // new
                                                       //
    #[account(seeds = [SEED_CONFIG], bump)]
    pub marketplace_config: Box<Account<'info, PlatformConfig>>,

    pub token_program: Program<'info, Token>, // new
    pub associated_token_program: Program<'info, AssociatedToken>, // new
    pub tokenmeta_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>, // bew
    pub rent: Sysvar<'info, Rent>,
}

pub fn mint_nft(
    ctx: Context<MintNft>,
    nft_name: String,
    nft_symbol: String,
    nft_uri: String,
    price: u64,
    kol_xid: u64,
) -> Result<()> {
    // let (seed, _) = Pubkey::find_program_address(
    //     &[SEED_ESCROW_WALLET, &kol_xid.to_le_bytes()],
    //     &pubkey!("HMd2zApS1UwdcZ1MFbGcqqpaVkdwqnoV3rTnTDLDqnEv"),
    // );
    //
    // msg!("Derived PDA: {}", seed);
    let Some(_) = ctx
        .accounts
        .marketplace_config
        .minters
        .iter()
        .find(|minter| minter.key() == ctx.accounts.signer.key())
    else {
        return Err(error::PermissionError::NotHavePermission.into());
    };

    let es_wallet = &mut ctx.accounts.es_wallet.load()?;
    let kol_wallet = match matches!(es_wallet.verified, 1) {
        true => es_wallet.linked_wallet,
        false => es_wallet.authority,
    };

    //init curve state
    ctx.accounts.nft_state.locked = 0;
    ctx.accounts.nft_state.owner = ctx.accounts.signer.key();
    ctx.accounts.nft_state.kol = kol_xid;
    ctx.accounts.nft_state.price = price;
    ctx.accounts.nft_state.starting_price = price;

    let cpi_context = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.nft_wallet.to_account_info(),
            authority: ctx.accounts.signer.to_account_info(),
        },
    );
    mint_to(cpi_context, 1)?;

    create_metadata_accounts_v3(
        CpiContext::new(
            ctx.accounts.tokenmeta_program.to_account_info(),
            CreateMetadataAccountsV3 {
                metadata: ctx.accounts.metadata_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                mint_authority: ctx.accounts.signer.to_account_info(),
                update_authority: ctx.accounts.signer.to_account_info(),
                payer: ctx.accounts.signer.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        ),
        DataV2 {
            name: nft_name,
            symbol: nft_symbol,
            uri: nft_uri,
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        },
        false, // Is mutable
        true,  // Update authority is signer
        None,  // Collection details
    )?;

    create_master_edition_v3(
        CpiContext::new(
            ctx.accounts.tokenmeta_program.to_account_info(),
            CreateMasterEditionV3 {
                edition: ctx.accounts.edition_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                update_authority: ctx.accounts.signer.to_account_info(),
                mint_authority: ctx.accounts.signer.to_account_info(),
                payer: ctx.accounts.signer.to_account_info(),
                metadata: ctx.accounts.metadata_account.to_account_info(),
                token_program: ctx.accounts.token_program.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        ),
        None, // Max Supply
    )?;

    emit!(NftMinted {
        locked: 0,
        price,
        owner: ctx.accounts.signer.key(),
        kol: kol_wallet,
        nft: ctx.accounts.mint.key(),
        xid: kol_xid
    });

    Ok(())
}
