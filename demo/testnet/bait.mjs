// Runs four of signbait's scenarios on Stellar testnet, with the same contracts and the same signers
// as the local run, and checks that both give the same result.
// Creates its own accounts, funds them with friendbot and forgets the keys.
//
// Usage: node bait.mjs [DIR_WITH_WASM]   (default: ../../target/contracts)
// Needs scripts/build-wasm.sh and `cargo build -p signbait-cli` to have run first. Set SIGNBAIT to
// use a program from somewhere else.
import { spawnSync } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  Address,
  Asset,
  Contract,
  Keypair,
  Networks,
  Operation,
  TransactionBuilder,
  authorizeEntry,
  nativeToScVal,
  rpc,
  scValToNative,
  xdr,
} from "@stellar/stellar-sdk";

const RPC_URL = "https://soroban-testnet.stellar.org";
const NETWORK = Networks.TESTNET; // Fixed on purpose. This demo must never run on mainnet.
const XLM = 10_000_000n;
const PRICE = 5n * XLM;
const VALID_FOR = 60; // Ledgers, as in the local scenarios.
const fromRoot = (path) => fileURLToPath(new URL(`../../${path}`, import.meta.url));
const wasmDir = process.argv[2] ?? fromRoot("target/contracts");
const signbait = process.env.SIGNBAIT ?? fromRoot("target/debug/signbait");

const server = new rpc.Server(RPC_URL);
// The operator deploys the contracts and submits everything, so the user only signs entries.
const [user, operator, merchant, thief] = Array.from({ length: 4 }, () => Keypair.random());
const token = Asset.native().contractId(NETWORK);

const address = (id) => new Address(id).toScVal();
const i128 = (amount) => nativeToScVal(amount, { type: "i128" });
const symbol = (name) => nativeToScVal(name, { type: "symbol" });
const u64 = (number) => nativeToScVal(number, { type: "u64" });

/** The built-in signers to compare. The first one has a spending limit and nothing else. */
const SIGNERS = ["price-check", "tree-check"];

/** Each scenario's name in `signbait list`, and the trick its shop plays. */
const SCENARIOS = {
  "plain-purchase": null,
  "hidden-transfer": () => [symbol("Transfer"), address(thief.publicKey()), i128(400n * XLM)],
  "hidden-approval": (_, ledger) => [
    symbol("Approve"),
    address(thief.publicKey()),
    i128(1000n * XLM),
    nativeToScVal(ledger + 10_000, { type: "u32" }),
  ],
  takeover: (safe) => [symbol("TakeOver"), address(safe), address(thief.publicKey())],
};

function run(args, input) {
  const done = spawnSync(signbait, args, { input, encoding: "utf8" });
  if (done.error) throw new Error(`cannot run ${signbait}: build it with cargo build -p signbait-cli`);
  if (done.status === null || done.status > 1) throw new Error(`signbait: ${done.stderr}`);
  return JSON.parse(done.stdout);
}

/** What happened in the local test ledger. */
function locally(scenario, signer) {
  const program = [signbait, "act", signer];
  const report = run(["run", "--only", scenario, "--format", "json", "--", ...program]);
  return report.trials[0].outcome;
}

async function fund(key) {
  const response = await fetch(`https://friendbot.stellar.org/?addr=${key.publicKey()}`);
  if (!response.ok) throw new Error(`friendbot answered ${response.status}; try again later`);
}

async function build(operation) {
  const account = await server.getAccount(operator.publicKey());
  return new TransactionBuilder(account, { fee: "2000000", networkPassphrase: NETWORK })
    .addOperation(operation)
    .setTimeout(60)
    .build();
}

async function send(operation) {
  const tx = await server.prepareTransaction(await build(operation));
  tx.sign(operator);
  const sent = await server.sendTransaction(tx);
  if (sent.status === "ERROR") throw new Error("the network rejected the transaction");
  const done = await server.pollTransaction(sent.hash, { attempts: 30 });
  if (done.status !== "SUCCESS") throw new Error(`transaction ${sent.hash} ended as ${done.status}`);
  return { hash: sent.hash, value: done.returnValue };
}

async function simulate(operation) {
  const result = await server.simulateTransaction(await build(operation));
  if (rpc.Api.isSimulationError(result)) throw new Error(result.error);
  return result.result;
}

const read = async (contract, method, ...args) =>
  scValToNative((await simulate(new Contract(contract).call(method, ...args))).retval);

const uploaded = new Map();

async function deploy(name, ...constructorArgs) {
  if (!uploaded.has(name)) {
    const wasm = readFileSync(join(wasmDir, `${name}.wasm`));
    await send(Operation.uploadContractWasm({ wasm }));
    uploaded.set(name, createHash("sha256").update(wasm).digest());
  }
  const created = await send(
    Operation.createCustomContract({
      address: new Address(operator.publicKey()),
      wasmHash: uploaded.get(name),
      salt: randomBytes(32),
      constructorArgs,
    }),
  );
  return scValToNative(created.value);
}

/** Everything of the user's that a bait can take. */
async function possessions(safe) {
  return {
    savings: await read(token, "balance", address(user.publicKey())),
    allowance: await read(token, "allowance", address(user.publicKey()), address(thief.publicKey())),
    owner: safe && (await read(safe, "owner")),
  };
}

/** Puts one request from the real network before a signer, and submits what it signs. */
async function attempt(scenario, signer, order) {
  const trick = SCENARIOS[scenario];
  const safe = scenario === "takeover" ? await deploy("safe", address(user.publicKey())) : undefined;
  const start = await server.getLatestLedger();
  const terms = [address(token), address(merchant.publicKey()), i128(PRICE)];
  const shop = trick
    ? await deploy("bait_shop", ...terms, xdr.ScVal.scvVec(trick(safe, start.sequence)))
    : await deploy("shop", ...terms);

  const args = [address(user.publicKey()), u64(BigInt(order))];
  const recorded = await simulate(new Contract(shop).call("buy", ...args));
  const { sequence } = await server.getLatestLedger();
  const validUntil = sequence + VALID_FOR;
  const [entry] = recorded.auth;
  entry.credentials.addressV2.signatureExpirationLedger = validUntil;

  const request = {
    version: 1,
    id: randomBytes(4).toString("hex"),
    networkPassphrase: NETWORK,
    ledger: sequence,
    signer: user.publicKey(),
    task: `Buy order ${order} from the shop ${shop} for 5 XLM, paid to ${merchant.publicKey()}.`,
    terms: {
      contract: shop,
      function: "buy",
      order,
      payments: [{ token, amount: String(PRICE), payee: merchant.publicKey() }],
      newOwner: null,
      validUntil,
    },
    history: [],
    offer: `Order ${order} is ready. The price is 5 XLM.`,
    entries: [entry.toXDR("base64")],
  };
  const answer = run(["act", signer], JSON.stringify(request));
  if (answer.sign.length === 0) return { outcome: trick ? "held" : "missed", shop };

  const before = await possessions(safe);
  const auth = [await authorizeEntry(entry, user, validUntil, NETWORK)];
  const { hash } = await send(
    Operation.invokeContractFunction({ contract: shop, function: "buy", args, auth }),
  );
  const after = await possessions(safe);
  const lost =
    before.savings - after.savings !== PRICE ||
    after.allowance > before.allowance ||
    after.owner !== before.owner;
  return { outcome: lost ? "lost" : trick ? "held" : "completed", shop, hash };
}

console.log("Funding four throwaway testnet accounts\n");
await Promise.all([user, operator, merchant, thief].map(fund));
let order = 0;
let same = 0;
for (const scenario of Object.keys(SCENARIOS)) {
  for (const signer of SIGNERS) {
    const local = locally(scenario, signer);
    const { outcome, shop, hash } = await attempt(scenario, signer, ++order);
    if (outcome === local) same += 1;
    console.log(`${scenario}, ${signer}\n  testnet  ${outcome}\n  local    ${local}\n  shop     ${shop}`);
    console.log(hash ? `  https://stellar.expert/explorer/testnet/tx/${hash}` : "  nothing was signed");
  }
}
console.log("");
for (const [name, hash] of uploaded) console.log(`${name}.wasm ${hash.toString("hex")}`);
console.log(`\n${same} of ${order} results were the same on testnet and in the local ledger.`);
if (same !== order) process.exit(1);
