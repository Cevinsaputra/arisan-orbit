// Deploy + demo Arisan Orbit on Stellar testnet (or futurenet via NETWORK).
// Reads throwaway friendbot identities created by stellar CLI; never prints secrets.
import * as StellarSdk from "@stellar/stellar-sdk";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";

const NET = process.env.NETWORK || "testnet";
const RPC = NET === "futurenet"
  ? "https://rpc-futurenet.stellar.org"
  : "https://soroban-testnet.stellar.org";
const PASSPHRASE = NET === "futurenet"
  ? "Test SDF Future Network ; October 2022"
  : StellarSdk.Networks.TESTNET;
const prefix = NET === "futurenet" ? "arisan-future-" : "arisan-";
const rpc = new StellarSdk.rpc.Server(RPC);

import { execSync } from "node:child_process";
function keypair(name) {
  const secret = execSync(
    `${homedir()}/workspace/tools/stellar keys secret ${prefix}${name}`,
    { encoding: "utf8" }).trim();
  return StellarSdk.Keypair.fromSecret(secret);
}

async function send(kp, op) {
  const account = await rpc.getAccount(kp.publicKey());
  let tx = new StellarSdk.TransactionBuilder(account, {
    fee: "1000000", networkPassphrase: PASSPHRASE })
    .addOperation(op).setTimeout(60).build();
  tx = await rpc.prepareTransaction(tx);
  tx.sign(kp);
  const sent = await rpc.sendTransaction(tx);
  if (sent.status === "ERROR") throw new Error(JSON.stringify(sent));
  let got;
  for (let i = 0; i < 30; i++) {
    got = await rpc.getTransaction(sent.hash);
    if (got.status !== "NOT_FOUND") break;
    await new Promise(r => setTimeout(r, 2000));
  }
  if (got.status !== "SUCCESS") throw new Error(`tx ${sent.hash}: ${got.status}`);
  return { hash: sent.hash, result: got.returnValue };
}

const admin = keypair("admin");
const members = ["ana", "budi", "citra"].map(keypair);
console.log("admin", admin.publicKey());
members.forEach((m, i) => console.log("member", i, m.publicKey()));

const wasm = readFileSync("target/wasm32v1-none/release/arisan_orbit.wasm");
const up = await send(admin, StellarSdk.Operation.uploadContractWasm({ wasm }));
const wasmHash = up.result.bytes();
console.log("wasm uploaded", up.hash);

const create = await send(admin, StellarSdk.Operation.createCustomContract({
  address: new StellarSdk.Address(admin.publicKey()),
  wasmHash,
  salt: StellarSdk.hash(Buffer.from("arisan-orbit-" + Date.now())),
}));
const contractId = StellarSdk.Address.fromScAddress(
  create.result.address()).toString();
console.log("CONTRACT_ID", contractId);

const contract = new StellarSdk.Contract(contractId);
const tokenId = StellarSdk.Asset.native().contractId(PASSPHRASE);
console.log("TOKEN_XLM_SAC", tokenId);
const addr = kp => new StellarSdk.Address(kp.publicKey()).toScVal();

await send(admin, contract.call("initialize",
  addr(admin), new StellarSdk.Address(tokenId).toScVal(),
  StellarSdk.nativeToScVal(100_000_000n, { type: "i128" }), // 10 XLM
  StellarSdk.nativeToScVal(members.map(m => new StellarSdk.Address(m.publicKey()))),
  StellarSdk.nativeToScVal(86400n, { type: "u64" })));
await send(admin, contract.call("start"));
console.log("circle started: 3 members, 10 XLM/round");

// Demo round 1: everyone contributes; 3rd releases 30 XLM pot to Ana.
for (const m of members) {
  const r = await send(m, contract.call("contribute", addr(m)));
  console.log("contributed", m.publicKey().slice(0, 8), r.hash);
}
console.log("round 1 complete — pot released to", members[0].publicKey());
console.log(JSON.stringify({ network: NET, contractId, tokenId }));
