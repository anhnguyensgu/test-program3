import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
import { Keypair, PublicKey } from "@solana/web3.js";
import { Dudes4sale } from "../target/types/dudes4sale";
import deployer from "../id.json";
import configKey from "../staging/dudes4sales_program-pre-prod-config.json";
import treasuryKey from "../staging/dudes4sales_program-pre-prod-treasury.json";
import minter from "../key.json";

describe("admin", () => {
  // Configure the client to use the local cluster.
  // anchor.setProvider(anchor.AnchorProvider.env());

  //const deployer = Keypair.fromSecretKey(
  //  bs58.decode(
  //  )
  //);

  const config = Keypair.fromSecretKey(new Uint8Array(configKey));
  const treasury = Keypair.fromSecretKey(new Uint8Array(treasuryKey));
  const minterKeyPair = Keypair.fromSecretKey(new Uint8Array(minter));

  const walletKeypair = Keypair.fromSecretKey(new Uint8Array(deployer));
  // const RPC_URL = "https://api.devnet.solana.com";
  const RPC_URL =
    "https://mainnet.helius-rpc.com/?api-key=d9c434c7-fa5f-4e26-b490-7d1e9c47627b";
  const wallet = new anchor.Wallet(walletKeypair);
  const connection = new anchor.web3.Connection(RPC_URL, "finalized");
  const provider = new anchor.AnchorProvider(connection, wallet, {
    commitment: "finalized",
  });
  anchor.setProvider(provider);
  const program = anchor.workspace.Dudes4sale as Program<Dudes4sale>;

  it("show key", async () => {
    const [platformConfig] = PublicKey.findProgramAddressSync(
      [Buffer.from("market_config")],
      program.programId
    );
    console.log(platformConfig.toString());
  });
  it("delegate minter", async () => {
    console.log("==========================");
    console.log("signer", minterKeyPair.publicKey.toString());
    console.log("==========================");
    const programDataAddress = PublicKey.findProgramAddressSync(
      [program.programId.toBytes()],
      new anchor.web3.PublicKey("BPFLoaderUpgradeab1e11111111111111111111111")
    )[0];
    const tx = await program.methods
      .delegateMinter(
        new PublicKey("DMyuYFjeGWzbF2XUojvsThAaDBzvp2fEVPYHURKwhyes")
      )
      .accounts({
        platformConfig: new PublicKey(
          "383nHdmyd8ZfmvUK3HUJcWXh2U2XdYmQg5g8EDX8XTqF"
        ),
        signer: new PublicKey("DMyuYFjeGWzbF2XUojvsThAaDBzvp2fEVPYHURKwhyes"),
        programData: programDataAddress,
      })
      .signers([])
      .rpc({ skipPreflight: false });
    console.log(`✅ Finished! ${tx}`);
  });
  it("edit nft price", async () => {
    console.log("==========================");
    console.log(program.provider.connection.rpcEndpoint);
    const nftMint = new PublicKey(
      "5vMqoCeSVj1PXXxzCSP1Ni5WccGiPQWk8rQ9KkohJxMV"
    );
    const [nftState] = PublicKey.findProgramAddressSync(
      [Buffer.from("nft_state"), nftMint.toBuffer()],
      program.programId
    );
    const tx = await program.methods
      .editPriceByAdmin(new BN(1000000))
      .accounts({
        signer: wallet.publicKey,
        nft: nftMint,
        curveState: nftState,
      })
      .signers([])
      .rpc();
    console.log(`✅ Finished! ${tx}`);
  });
  it("admin initialize platformConfig", async () => {
    const [platformConfig] = PublicKey.findProgramAddressSync(
      [Buffer.from("market_config")],
      program.programId
    );
    const programDataAddress = PublicKey.findProgramAddressSync(
      [program.programId.toBytes()],
      new anchor.web3.PublicKey("BPFLoaderUpgradeab1e11111111111111111111111")
    )[0];
    let treauryAddress = new PublicKey(
      // "4hyX5L9RfBpkbtUM9CfRwwPmCbDbgnPDbm3kKWJukv1o"
      "G1LtzhtFhGzeiqKkaV38gNmX4B2mS7MDcj3j4v5m18tq"
    );
    console.log("==========================");
    console.log("connnection", connection.rpcEndpoint);
    console.log("config publicKey", platformConfig.toString());
    console.log("treasury", treauryAddress.toString());
    console.log("programId", programDataAddress);
    console.log("==========================");
    const lockCurveFee = 20;
    const platformFee = 5;
    const kolShare = 45;
    const ownerShare = 50;
    const nextCurve = 10;
    const lock_duration = 60 * 60;
    const bid_duration = 60 * 60;
    const tx = await program.methods
      .editConfig(
        lockCurveFee,
        platformFee,
        kolShare,
        ownerShare,
        nextCurve,
        lock_duration,
        bid_duration
      )
      .accounts({
        treasury: treauryAddress,
        signer: wallet.publicKey,
        programData: programDataAddress,
      })
      .signers([])
      .rpc({ skipPreflight: false });
    console.log(`✅ Finished! ${tx}`);
  });
});
