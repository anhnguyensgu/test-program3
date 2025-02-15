import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
import { getAssociatedTokenAddressSync } from "@solana/spl-token";
import { Keypair, PublicKey } from "@solana/web3.js";
import { BN } from "bn.js";
import { Dudes4sale } from "../target/types/dudes4sale";
import {
  wallet1,
  wallet2,
  creator as creatorWallet,
  config as configWallet,
  treasury as treasuryWallet,
} from "../wallets.json";

describe("nft-platform", () => {
  // Configure the client to use the local cluster.
  // anchor.setProvider(anchor.AnchorProvider.env());

  console.log("==========", configWallet);
  const walletKeypair = Keypair.fromSecretKey(bs58.decode(wallet1));
  const buyerWallet = Keypair.fromSecretKey(bs58.decode(wallet2));
  const config = Keypair.fromSecretKey(bs58.decode(configWallet));
  const treasury = Keypair.fromSecretKey(bs58.decode(treasuryWallet));
  const creator = Keypair.fromSecretKey(bs58.decode(creatorWallet));

  const wallet = new anchor.Wallet(buyerWallet);
  const connection = new anchor.web3.Connection(
    anchor.web3.clusterApiUrl("devnet"),
    "confirmed"
  );
  const provider = new anchor.AnchorProvider(connection, wallet, {
    commitment: "processed",
  });
  anchor.setProvider(provider);
  const program = anchor.workspace.Dudes4sale as Program<Dudes4sale>;

  //const umi = createUmi("https://api.devnet.solana.com")
  //  .use(dasApi())
  //  .use(walletAdapterIdentity(wallet))
  //  .use(mplTokenMetadata());

  it("Make bid", async () => {
    const bidder = walletKeypair.publicKey;
    const bidLockWallet = new anchor.web3.PublicKey(
      "7pr7t6PRi2SxRL85KogqUqQ6ppiKP7iDsAaQhqnXWvwR"
    );

    const params = { amount: 1_000_0000, expiry: new Date().getTime() / 1000 };
    const tx = await program.methods
      .makeBid(new BN(params.amount), new BN(params.expiry))
      .accounts({
        bidder,
        nft: new anchor.web3.PublicKey(
          "5gNgD4cY3rBb8Mmp63nswEegZ52cgjFy5SQcitLbSogv"
        ),
        bidderEscrowWallet: bidLockWallet,
      })
      .signers([])
      .rpc();

    console.log(tx);
    const balance = await anchor
      .getProvider()
      .connection.getBalance(bidLockWallet);
    console.log(balance);
  });

  it("buy nft", async () => {
    console.log("buyerWallet", buyerWallet.publicKey.toString());
    console.log("treasury", treasury.publicKey.toString());
    console.log("seller", walletKeypair.publicKey.toString());
    console.log("creator", creator.publicKey.toString());
    console.log("marketplaceConfig", config.publicKey.toString());
    const nftMint = new PublicKey(
      "4wzRryFcNZWHUq9pMhk5DebdaC2gjR9SQeoNSxQFF2hD"
    );

    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );
    //const [nftState] = PublicKey.findProgramAddressSync(
    //  [Buffer.from("nft_state"), Buffer.from(nftMint)],
    //  program.programId
    //);
    console.log(nftState);
    const tx = await program.methods
      .buy()
      .accounts({
        signer: wallet.publicKey,
        mint: new PublicKey(nftMint),
        nftState: nftState,
        treasury: treasury.publicKey,
        seller: buyerWallet.publicKey,
        kol: creator.publicKey,
        marketplaceConfig: config.publicKey,
      })
      .signers([])
      .rpc();

    console.log(`✅ Finished! ${tx}`);
  });
  it("Mint nft", async () => {
    const price = new BN(1000000000);
    const nftMint = Keypair.generate();

    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.publicKey.toBuffer()],
      program.programId
    );
    const nftWallet = getAssociatedTokenAddressSync(
      nftMint.publicKey,
      nftState,
      true
    );
    const programDataAddress = PublicKey.findProgramAddressSync(
      [program.programId.toBytes()],
      new anchor.web3.PublicKey("BPFLoaderUpgradeab1e11111111111111111111111")
    )[0];

    const metadata = {
      name: "dtc lgbt",
      symbol: "DTC",
      uri: `http://metadata.dtc67.com/${nftMint.publicKey.toString()}/token_meta.json`,
    };

    console.log("nft_state", nftState.toString());
    console.log("nft_wallet", nftWallet.toString());
    console.log("nft_mint", nftMint.publicKey.toString());
    console.log("minter", wallet.publicKey.toString());

    const tx = await program.methods
      .mintNft(
        metadata.name,
        metadata.symbol,
        metadata.uri,
        price,
        creator.publicKey
      )
      .accounts({
        signer: wallet.publicKey,
        mint: nftMint.publicKey,
        nftState: nftState,
        nftWallet: nftWallet,
        marketplaceConfig: config.publicKey,
        programData: programDataAddress,
      })
      .signers([nftMint])
      .rpc();

    const connection = anchor.getProvider().connection;
    console.log(tx);

    const info = await connection.getTransaction(tx, {
      commitment: "confirmed",
    });
    console.log("info", info);
  });
  it("Generate key", async () => {
    const key = Keypair.generate();
    console.log(bs58.encode(key.secretKey));
  });

  it("full flow mint", async () => {
    const key = Keypair.generate();
    console.log(bs58.encode(key.secretKey));
  });

  it("Is initialized!", async () => {
    // Add your test here.

    console.log("==========================");
    console.log("config publicKey", config.publicKey.toString());
    console.log("treasury", treasury.publicKey);
    console.log("==========================");
    const lockCurveFee = 20;
    const platformFee = 5;
    const kolShare = 45;
    const ownerShare = 50;
    const nextCurve = 10;
    const tx = await program.methods
      .initialize(lockCurveFee, platformFee, kolShare, ownerShare, nextCurve)
      .accounts({
        platformConfig: config.publicKey,
        treasury: treasury.publicKey,
        signer: wallet.publicKey,
      })
      .signers([config])
      .rpc({ skipPreflight: false });
    console.log(`✅ Finished! ${tx}`);
  });
});
