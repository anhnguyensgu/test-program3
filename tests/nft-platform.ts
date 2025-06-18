import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
import { lamports } from "@metaplex-foundation/umi";
import { getAssociatedTokenAddressSync } from "@solana/spl-token";
import {
  ComputeBudgetProgram,
  Keypair,
  LAMPORTS_PER_SOL,
  PublicKey,
  sendAndConfirmTransaction,
  Transaction,
} from "@solana/web3.js";
import axios from "axios";
import { BN } from "bn.js";

import { Dudes4sale } from "../target/types/dudes4sale";
import {
  config as configWallet,
  creator as creatorWallet,
  treasury as treasuryWallet,
  wallet1,
  wallet2,
} from "../wallets.json";

import deployer from "../staging/friendfun-staging-keypair.json";
import configKey from "../staging/friendfun-staging-config.json";
import treasuryKey from "../staging/friendfun-staging-treasury.json";

describe("admin-nft-platform", () => {
  // Configure the client to use the local cluster.
  // anchor.setProvider(anchor.AnchorProvider.env());

  const walletKeypair = Keypair.fromSecretKey(new Uint8Array(deployer));
  const buyerWallet = Keypair.fromSecretKey(bs58.decode(wallet2));
  const bidderWallet = Keypair.fromSecretKey(bs58.decode(wallet1));
  //const config = Keypair.fromSecretKey(new Uint8Array(configKey));
  const config = Keypair.fromSecretKey(bs58.decode(configWallet));
  const treasury = Keypair.fromSecretKey(bs58.decode(treasuryWallet));
  // const treasury = Keypair.fromSecretKey(new Uint8Array(treasuryKey));
  const creator = Keypair.fromSecretKey(bs58.decode(creatorWallet));
  // console.log("wallet", walletKeypair.publicKey.toString());
  console.log("treasury", treasury.publicKey.toString());
  console.log("config", config.publicKey.toString());
  const nftMint = new PublicKey("H8fQRNupmWaF4Ksjts3MhNGqbYLFcXSz58jQEyZNhPvf");

  const url = anchor.web3.clusterApiUrl("devnet");
  const wallet = new anchor.Wallet(buyerWallet);
  const connection = new anchor.web3.Connection(url, "confirmed");
  const provider = new anchor.AnchorProvider(connection, wallet, {
    commitment: "processed",
  });
  anchor.setProvider(provider);
  const program = anchor.workspace.Dudes4sale as Program<Dudes4sale>;

  // const umi = createUmi("https://api.devnet.solana.com")
  //   .use(dasApi())
  //   .use(walletAdapterIdentity(wallet))
  //   .use(mplTokenMetadata());

  it("lock curve", async () => {
    console.log("buyerWallet", bidderWallet.publicKey.toString());
    console.log("treasury", treasury.publicKey.toString());
    console.log("seller", walletKeypair.publicKey.toString());
    console.log("creator", creator.publicKey.toString());
    console.log("marketplaceConfig", config.publicKey.toString());
    // const nftMint = new PublicKey(
    //   "5eaAwAn7mqt5M3HLqpMcayXh39qjas7Vt98mUXxcWF4C"
    // );

    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );
    console.log(nftState);
    const tx = await program.methods
      .lockCurve()
      .accounts({
        signer: walletKeypair.publicKey,
        nft: new PublicKey(nftMint),
        curveState: nftState,
        treasury: new PublicKey("4hyX5L9RfBpkbtUM9CfRwwPmCbDbgnPDbm3kKWJukv1o"),
        marketplaceConfig: new PublicKey(
          "383nHdmyd8ZfmvUK3HUJcWXh2U2XdYmQg5g8EDX8XTqF"
        ),
      })
      .signers([walletKeypair])
      .rpc();

    console.log(`✅ Finished! ${tx}`);
  });

  it("cancel bid", async () => {
    // let nftMint = new anchor.web3.PublicKey(
    //   "5eaAwAn7mqt5M3HLqpMcayXh39qjas7Vt98mUXxcWF4C"
    // );
    const [bidEscrow] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("dudebid"),
        nftMint.toBuffer(),
        buyerWallet.publicKey.toBuffer(),
        Buffer.from("dudebid_escrow"),
      ],
      program.programId
    );

    const [bidData] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("dudebid"),
        nftMint.toBuffer(),
        buyerWallet.publicKey.toBuffer(),
      ],
      program.programId
    );
    const tx = await program.methods
      .cancelBid()
      .accounts({
        bidder: buyerWallet.publicKey,
        nft: nftMint,
        bidData,
        bidEscrow,
        treasury: new PublicKey("4hyX5L9RfBpkbtUM9CfRwwPmCbDbgnPDbm3kKWJukv1o"),
        marketplaceConfig: new PublicKey(
          "383nHdmyd8ZfmvUK3HUJcWXh2U2XdYmQg5g8EDX8XTqF"
        ),
      })
      .signers([buyerWallet])
      .rpc();

    console.log(tx);
  });
  it("make bid", async () => {
    // let nftMint = new anchor.web3.PublicKey(
    //   "5eaAwAn7mqt5M3HLqpMcayXh39qjas7Vt98mUXxcWF4C"
    // );
    const params = {
      amount: 2222222,
      expiry: new Date().getTime() / 1000 + 86400,
    };
    const [bidData] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("dudebid"),
        nftMint.toBuffer(),
        buyerWallet.publicKey.toBuffer(),
      ],
      program.programId
    );

    const [bidEscrow] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("dudebid"),
        nftMint.toBuffer(),
        buyerWallet.publicKey.toBuffer(),
        Buffer.from("dudebid_escrow"),
      ],
      program.programId
    );

    console.log("bid data", bidData.toString());
    console.log("bidEscrow", bidEscrow.toString());

    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );
    const tx = await program.methods
      .makeBid(new BN(params.amount), new BN(params.expiry))
      //.cancelBid()
      .accounts({
        bidder: buyerWallet.publicKey,
        nft: nftMint,
        nftState,
        bidData,
        bidEscrow,
        treasury: new PublicKey("4hyX5L9RfBpkbtUM9CfRwwPmCbDbgnPDbm3kKWJukv1o"),
        marketplaceConfig: new PublicKey(
          "383nHdmyd8ZfmvUK3HUJcWXh2U2XdYmQg5g8EDX8XTqF"
        ),
      })
      .signers([buyerWallet])
      .rpc();

    console.log(tx);
  });

  it("accept bid", async () => {
    const config_temp = new PublicKey(
      "383nHdmyd8ZfmvUK3HUJcWXh2U2XdYmQg5g8EDX8XTqF"
    );
    console.log("buyerWallet", walletKeypair.publicKey.toString());
    console.log("treasury", treasury.publicKey.toString());
    console.log("seller", walletKeypair.publicKey.toString());
    console.log("creator", creator.publicKey.toString());
    console.log("marketplaceConfig", config.publicKey.toString());
    // const nftMint = new PublicKey(
    //   "5eaAwAn7mqt5M3HLqpMcayXh39qjas7Vt98mUXxcWF4C"
    // );

    const xid = 62625508n;

    const seedBuffer = Buffer.alloc(8);
    seedBuffer.writeBigUInt64LE(xid);
    const [esWallet] = PublicKey.findProgramAddressSync(
      [Buffer.from("escorw_wallet"), seedBuffer],
      program.programId
    );

    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );

    const [bidData] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("dudebid"),
        nftMint.toBuffer(),
        buyerWallet.publicKey.toBuffer(),
      ],
      program.programId
    );

    const [bidEscrow] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("dudebid"),
        nftMint.toBuffer(),
        buyerWallet.publicKey.toBuffer(),
        Buffer.from("dudebid_escrow"),
      ],
      program.programId
    );
    // const [nftState] = PublicKey.findProgramAddressSync(
    //   [Buffer.from("nft_state"), Buffer.from(nftMint)],
    //   program.programId
    //);
    console.log(nftState);

    const [liquidityPool] = PublicKey.findProgramAddressSync(
      [Buffer.from("liquidity_pool"), config_temp.toBuffer()],
      program.programId
    );
    const tx = await program.methods
      .acceptBid(new BN("62625508"))
      .accounts({
        authority: buyerWallet.publicKey,
        nft: nftMint,
        nftState,
        esWallet,
        bidData,
        bidEscrow,
        kol: new PublicKey("HNjMQahmsKzCxdWKHqtUJ9Jy7yaJD1SdoRV4rVcec6r1"),
        treasury: new PublicKey("4hyX5L9RfBpkbtUM9CfRwwPmCbDbgnPDbm3kKWJukv1o"),
        marketplaceConfig: new PublicKey(
          "383nHdmyd8ZfmvUK3HUJcWXh2U2XdYmQg5g8EDX8XTqF"
        ),
        lpWallet: liquidityPool,
        nftOwner: walletKeypair.publicKey,
      })
      .signers([walletKeypair])
      .rpc({ skipPreflight: false });

    console.log(`✅ Finished! ${tx}`);
  });
  it("edit nft", async () => {
    const nftMint = new PublicKey(
      "HhRo8Zfe4ycgfQbFBDDvRZpHo2waP1q35Vci8aLDYSCu"
    );
    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );
    const tx = await program.methods
      .editPrice(new BN("101144255"))
      //.revertPrice()
      .accounts({
        signer: wallet.publicKey,
        nft: nftMint,
        curveState: nftState,
      })
      .signers([])
      .rpc();
    console.log(`✅ Finished! ${tx}`);
  });
  it("sell to lp", async () => {
    console.log("buyerWallet", buyerWallet.publicKey.toString());
    console.log("treasury", treasury.publicKey.toString());
    console.log("seller", walletKeypair.publicKey.toString());
    console.log("creator", creator.publicKey.toString());
    console.log("marketplaceConfig", config.publicKey.toString());
    const nftMint = new PublicKey(
      "Lzeo9N4XQ9Bnv8SjPnE21JDAv2uA8EtE1pxkSLnUAgx"
    );

    const xid = 1031503826019393536n;

    const seedBuffer = Buffer.alloc(8);
    seedBuffer.writeBigUInt64LE(xid);

    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );

    const [liquidityPool] = PublicKey.findProgramAddressSync(
      [Buffer.from("liquidity_pool"), config.publicKey.toBuffer()],
      program.programId
    );
    // const [nftState] = PublicKey.findProgramAddressSync(
    //   [Buffer.from("nft_state"), Buffer.from(nftMint)],
    //   program.programId
    //);
    console.log(nftState);
    const tx = await program.methods
      .sellLp()
      .accounts({
        signer: wallet.publicKey,
        nft: new PublicKey(nftMint),
        marketplaceConfig: config.publicKey,
        curveState: nftState,
        lpWallet: liquidityPool,
      })
      .signers([buyerWallet])
      .rpc();

    console.log(`✅ Finished! ${tx}`);
  });
  it("buy nft", async () => {
    const config_temp = new PublicKey(
      "383nHdmyd8ZfmvUK3HUJcWXh2U2XdYmQg5g8EDX8XTqF"
    );
    const seller = new PublicKey(
      "DMyuYFjeGWzbF2XUojvsThAaDBzvp2fEVPYHURKwhyes"
    );
    console.log("buyerWallet", buyerWallet.publicKey.toString());
    console.log("treasury", treasury.publicKey.toString());
    console.log("seller", seller.toString());
    console.log("creator", creator.publicKey.toString());
    console.log("marketplaceConfig", config_temp.toString());
    console.log("program id", program.programId.toString());

    const xid = 62625508n;

    const seedBuffer = Buffer.alloc(8);
    seedBuffer.writeBigUInt64LE(xid);
    const [esWallet] = PublicKey.findProgramAddressSync(
      [Buffer.from("escorw_wallet"), seedBuffer],
      program.programId
    );

    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );

    const [liquidityPool] = PublicKey.findProgramAddressSync(
      [Buffer.from("liquidity_pool"), config_temp.toBuffer()],
      program.programId
    );
    // const [nftState] = PublicKey.findProgramAddressSync(
    //   [Buffer.from("nft_state"), Buffer.from(nftMint)],
    //   program.programId
    //);
    //need to init treasury
    console.log(nftState);
    try {
      const tx = await program.methods
        .buy(new BN("62625508"))
        .accounts({
          signer: walletKeypair.publicKey,
          nftState: nftState,
          mint: new PublicKey(nftMint),
          esWallet,
          treasury: new PublicKey(
            "4hyX5L9RfBpkbtUM9CfRwwPmCbDbgnPDbm3kKWJukv1o"
          ),
          seller: new PublicKey("DMyuYFjeGWzbF2XUojvsThAaDBzvp2fEVPYHURKwhyes"),
          //seller: liquidityPool,
          kol: new PublicKey("HNjMQahmsKzCxdWKHqtUJ9Jy7yaJD1SdoRV4rVcec6r1"),
          marketplaceConfig: config_temp,
          lpWallet: liquidityPool,
        })
        .signers([walletKeypair])
        .rpc();
      console.log(`✅ Finished! ${tx}`);
    } catch (err) {
      console.log("error", err);
      throw err;
    }
  });
  it("Mint nft", async () => {
    const price = new BN(10000000);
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
    // const programDataAddress = PublicKey.findProgramAddressSync(
    //   [program.programId.toBytes()],
    //   new anchor.web3.PublicKey("BPFLoaderUpgradeab1e11111111111111111111111")
    // )[0];

    const metadata = {
      name: "Thang gay lgbt",
      symbol: "SKY",
      uri: `http://metadata.dtc67.com/${nftMint.publicKey.toString()}/token_meta.json`,
    };

    const xidBn = new BN("1234567891");

    const xid = 1234567891n;

    const seedBuffer = Buffer.alloc(8);
    seedBuffer.writeBigUInt64LE(xid);
    const [esWallet] = PublicKey.findProgramAddressSync(
      [Buffer.from("escorw_wallet"), seedBuffer],
      program.programId
    );

    console.log("nft_state", nftState.toString());
    console.log("nft_wallet", nftWallet.toString());
    console.log("nft_mint", nftMint.publicKey.toString());
    console.log("minter", wallet.publicKey.toString());
    console.log("esWallet", esWallet.toString());
    console.log("config", config.publicKey.toString());
    console.log("programData", buyerWallet.secretKey);

    const tx = await program.methods
      .mintNft(
        metadata.name,
        metadata.symbol,
        metadata.uri,
        price,
        new BN("1234567891")
      )
      .accounts({
        signer: buyerWallet.publicKey,
        mint: nftMint.publicKey,
        nftState: nftState,
        nftWallet: nftWallet,
        esWallet,
        marketplaceConfig: config.publicKey,
        programData: programDataAddress,
      })
      .signers([nftMint, buyerWallet])
      .rpc();

    const connection = anchor.getProvider().connection;
    console.log(tx);

    const info = await connection.getTransaction(tx, {
      commitment: "confirmed",
    });
    console.log("info", info);
  });

  it("test abc", async () => {});
  it("initialize escrow", async () => {
    const xid = 1085174548096376832n;

    const seedBuffer = Buffer.alloc(8);
    seedBuffer.writeBigUInt64LE(xid);
    const [esWallet] = PublicKey.findProgramAddressSync(
      [Buffer.from("escorw_wallet"), seedBuffer],
      program.programId
    );

    const [tempAuthority] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("escorw_wallet"),
        seedBuffer,
        Buffer.from("escorw_wallet_authority"),
      ],
      program.programId
    );
    console.log(tempAuthority);
    console.log(esWallet);
    console.log("escrow wallet", tempAuthority.toString());
    const tx = await program.methods
      .withdrawEscrowWallet(new BN("1085174548096376832"))
      .accounts({
        signer: wallet.publicKey,
        esWallet,
        tempAuthority,
      })
      .signers([])
      .rpc();
    console.log(`✅ Finished! ${tx}`);
  });

  it("full flow mint", async () => {
    var b64string = `AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAAMGHIsQ0EhLatVih5YWIx//11Oo8+X3jiBStmPcHwImgIU94nOx1qwZGdHv0ECrWGk35m0IMLfoF8JAglDUvwoZF2OY7+/hvzGyZ+Hii0GNbwy14iXjRR8eR3ToLCVEqsAJAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGp9UXGSxcUSGMyUw9SvF/WNruCJuh/UTj29mKAAAAAEemqVAK/KQ9WLMxivKZPmrhXuqUab35GhoUdWbmPI12AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBQUAAgEDBBCOZf2YZ2V7fgBglIKAUA8P`;
    var buf = Buffer.from(b64string, "base64"); // Ta-da
    const transaction = Transaction.from(buf);
    console.log(transaction);

    const tx = await sendAndConfirmTransaction(connection, transaction, [
      walletKeypair,
    ]);

    console.log(`✅ Finished escrow! ${tx} `);
    //const key = Keypair.generate();
    //console.log(bs58.encode(key.secretKey));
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

  it("integrate with api", async () => {
    console.log("aaaa");
    interface KolsResponse {
      id: string;
      register_date: string;
      followers_count: number;
      score: number;
    }

    const apiUrl = "https://staging-api.dtc67.com/";
    //const apiUrl = "http://localhost:8080";

    async function fetchKOLs(
      last_id: string = "",
      limit: number = 100
    ): Promise<Array<KolsResponse>> {
      const { data } = await axios.get(`${apiUrl}/api/v1/kols`, {
        params: {
          limit,
          last_id,
        },
      });
      console.log(data.data);
      return data.data;
    }

    interface TokenMetaResponse {
      symbol: string;
      name: string;
      uri: string;
    }

    interface TokenMetatRequest {
      nft: string;
      xid: string;
      description: string;
    }

    // @ts-ignore
    async function createTokenMeta(
      req: TokenMetatRequest
    ): Promise<TokenMetaResponse> {
      const { data } = await axios.post(`${apiUrl}/api/v1/token_meta`, req, {
        headers: {
          "Content-Type": "application/json",
        },
      });

      return data.data;
    }

    function calculateYearsSince(dateString: string) {
      const registerDate = new Date(dateString);
      const now = new Date();

      let years = now.getFullYear() - registerDate.getFullYear();

      // Adjust if the current month/day is before the registration month/day
      if (
        now.getMonth() < registerDate.getMonth() ||
        (now.getMonth() === registerDate.getMonth() &&
          now.getDate() < registerDate.getDate())
      ) {
        years--;
      }

      return years;
    }

    async function main() {
      const result = await fetchKOLs("1457397840569765892", 1);
      console.log(result.length);
      const nfts = result.map(
        ({ register_date, id, score, followers_count }) => {
          const yearsSinceRegistration = calculateYearsSince(register_date);
          const bonus = yearsSinceRegistration >= 4 ? 1 : 0;
          const nftPrice = followers_count * 0.0000001 + bonus + score * 0.001;

          console.log("Years since registration:", yearsSinceRegistration);
          console.log("Bonus:", bonus);
          console.log("NFT Price:", nftPrice);
          let mintRequest: MintRequest = {
            xid: id,
            price: Math.floor(nftPrice * LAMPORTS_PER_SOL).toString(),
          };
          console.log(mintRequest); // Logs: "Async operation complete!"
          return mintRequest;
        }
      );
      let chunks: Array<any> = [];
      let chunkSize = 10;
      for (let i = 0; i < nfts.length; i += chunkSize) {
        chunks.push(nfts.slice(i, i + chunkSize));
      }

      for (let i = 0; i < chunks.length; i++) {
        const promises = chunks[i].map((a: any) => mint(a));
        await Promise.all(promises);
        await sleep(20000); // Sleep for 5000 milliseconds (5 seconds)
      }
      console.log("After async operation");
    }

    function sleep(ms: number): Promise<void> {
      return new Promise((resolve) => setTimeout(resolve, ms));
    }

    interface MintRequest {
      price: string;
      xid: string;
    }
    //@ts-ignore
    async function mint({ price: p, xid }: MintRequest) {
      const price = new BN(p);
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

      const { name, symbol, uri }: TokenMetaResponse = await createTokenMeta({
        nft: nftMint.publicKey.toString(),
        xid,
        description: "this is the first generation",
      });
      console.log(name, symbol, uri);

      console.log("nft_state", nftState.toString());
      console.log("nft_wallet", nftWallet.toString());
      console.log("nft_mint", nftMint.publicKey.toString());
      console.log("minter", wallet.publicKey.toString());
      const numericString = xid;
      const bigIntValue = BigInt(numericString);

      const seedBuffer = Buffer.alloc(8);
      seedBuffer.writeBigUInt64LE(bigIntValue);
      const [esWallet] = PublicKey.findProgramAddressSync(
        [Buffer.from("escorw_wallet"), seedBuffer],
        program.programId
      );
      const extraComputeUnitsIx = ComputeBudgetProgram.setComputeUnitPrice({
        microLamports: 400000, // additional compute units to request
      });

      //const [tempAuthority] = PublicKey.findProgramAddressSync(
      //  [
      //    Buffer.from("escorw_wallet"),
      //    seedBuffer,
      //    Buffer.from("escorw_wallet_authority"),
      //  ],
      //  program.programId
      //);
      //console.log("escrow wallet", tempAuthority.toString());
      //try {
      //  const tx1 = await program.methods
      //    .initializeEscrowWallet(new BN(xid))
      //    .accounts({
      //      signer: wallet.publicKey,
      //      esWallet,
      //      tempAuthority,
      //    })
      //    .signers([])
      //    .rpc();
      //  console.log(`✅ Finished escrow! ${tx1} `);
      //} catch (err) {
      //  console.log("failed", xid, err);
      //}
      //
      ////minttt
      console.log("nft_state", nftState.toString());
      console.log("nft_wallet", nftWallet.toString());
      console.log("nft_mint", nftMint.publicKey.toString());
      console.log("minter", wallet.publicKey.toString());
      console.log("esWallet", esWallet.toString());
      console.log("config", config.publicKey.toString());
      console.log("programData", programDataAddress.toString());
      const transaction = new Transaction();
      transaction.add(extraComputeUnitsIx);

      const instr = await program.methods
        .mintNft(name, symbol.toString(), uri, price, new BN(xid))
        .accounts({
          signer: wallet.publicKey,
          mint: nftMint.publicKey,
          nftState: nftState,
          nftWallet: nftWallet,
          esWallet,
          marketplaceConfig: config.publicKey,
          programData: programDataAddress,
        })
        .instruction();
      transaction.add(instr);

      const computeUnitInstruction = ComputeBudgetProgram.setComputeUnitLimit({
        units: 4000000,
      });

      transaction.add(computeUnitInstruction);

      const tx = await sendAndConfirmTransaction(connection, transaction, [
        walletKeypair,
        nftMint,
      ]);

      console.log(`✅ Finished escrow! ${tx} `);
    }
    await main();
  });
});
