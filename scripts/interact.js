const anchor = require("@anchor-lang/core");
const { mkdirSync, readFileSync, writeFileSync } = require("node:fs");
const { resolve } = require("node:path");

async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const idlPath = resolve(__dirname, "..", "target", "idl", "solana_zero_to_hero_2.json");
  const idl = JSON.parse(readFileSync(idlPath, "utf8"));
  const program = new anchor.Program(idl, provider);
  const counter = anchor.web3.Keypair.generate();

  const initializeSignature = await program.methods
    .initialize()
    .accounts({
      counter: counter.publicKey,
      authority: provider.wallet.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .signers([counter])
    .rpc();

  const incrementSignature = await program.methods
    .increment()
    .accounts({
      counter: counter.publicKey,
      authority: provider.wallet.publicKey,
    })
    .rpc();

  const counterAccount = await program.account.counter.fetch(counter.publicKey);
  const clusterSuffix = "?cluster=devnet";
  const report = {
    programId: program.programId.toBase58(),
    authority: provider.wallet.publicKey.toBase58(),
    counter: counter.publicKey.toBase58(),
    initializeSignature,
    incrementSignature,
    deployExplorer: `https://explorer.solana.com/address/${program.programId.toBase58()}${clusterSuffix}`,
    initializeExplorer: `https://explorer.solana.com/tx/${initializeSignature}${clusterSuffix}`,
    incrementExplorer: `https://explorer.solana.com/tx/${incrementSignature}${clusterSuffix}`,
    counterValue: counterAccount.count.toString(),
  };

  const submissionDir = resolve(__dirname, "..", "submission");
  mkdirSync(submissionDir, { recursive: true });
  writeFileSync(
    resolve(submissionDir, "devnet-artifacts.json"),
    `${JSON.stringify(report, null, 2)}\n`,
  );

  console.log(JSON.stringify(report, null, 2));
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
