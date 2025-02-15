//import * as anchor from "@coral-xyz/anchor";
//import { Program } from "@coral-xyz/anchor";
//import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
//import { Keypair, PublicKey } from "@solana/web3.js";
//import { Dudes4sale } from "../target/types/dudes4sale";
//
//describe("admin", () => {
//  // Configure the client to use the local cluster.
//  // anchor.setProvider(anchor.AnchorProvider.env());
//
//  //const deployer = Keypair.fromSecretKey(
//  //  bs58.decode(
//  //  )
//  //);
//
//  const config = Keypair.fromSecretKey(
//    bs58.decode(
//    )
//  );
//  const treasury = Keypair.fromSecretKey(
//    bs58.decode(
//    )
//  );
//
//  const walletKeypair = Keypair.fromSecretKey(
//    bs58.decode(
//    )
//  );
//
//  //const wallet = new anchor.Wallet(deployer);
//  const connection = new anchor.web3.Connection(
//    anchor.web3.clusterApiUrl("devnet"),
//    "confirmed"
//  );
//  const provider = new anchor.AnchorProvider(connection, wallet, {
//    commitment: "processed",
//  });
//  anchor.setProvider(provider);
//  const program = anchor.workspace.Dudes4sale as Program<Dudes4sale>;
//
//  it("Delegate minter", async () => {
//    console.log("==========================");
//    console.log("minter", walletKeypair.publicKey.toString());
//    console.log("signer", deployer.publicKey.toString());
//    console.log("==========================");
//    const programDataAddress = PublicKey.findProgramAddressSync(
//      [program.programId.toBytes()],
//      new anchor.web3.PublicKey("BPFLoaderUpgradeab1e11111111111111111111111")
//    )[0];
//    const tx = await program.methods
//      .delegateMinter(
//        new PublicKey("7pr7t6PRi2SxRL85KogqUqQ6ppiKP7iDsAaQhqnXWvwR")
//      )
//      .accounts({
//        platformConfig: config.publicKey,
//        signer: wallet.publicKey,
//        programData: programDataAddress,
//      })
//      .signers([])
//      .rpc({ skipPreflight: false });
//    console.log(`✅ Finished! ${tx}`);
//  });
//  it("initialize platformConfig", async () => {
//    console.log("==========================");
//    console.log("config publicKey", config.publicKey.toString());
//    console.log("treasury", treasury.publicKey);
//    console.log("==========================");
//    const programDataAddress = PublicKey.findProgramAddressSync(
//      [program.programId.toBytes()],
//      new anchor.web3.PublicKey("BPFLoaderUpgradeab1e11111111111111111111111")
//    )[0];
//    const lockCurveFee = 20;
//    const platformFee = 5;
//    const kolShare = 45;
//    const ownerShare = 50;
//    const nextCurve = 10;
//    const tx = await program.methods
//      .initialize(lockCurveFee, platformFee, kolShare, ownerShare, nextCurve)
//      .accounts({
//        platformConfig: config.publicKey,
//        treasury: treasury.publicKey,
//        signer: wallet.publicKey,
//        programData: programDataAddress,
//      })
//      .signers([config])
//      .rpc({ skipPreflight: false });
//    console.log(`✅ Finished! ${tx}`);
//  });
//});
