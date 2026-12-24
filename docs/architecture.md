# Architecture

## One trial

```mermaid
sequenceDiagram
    participant H as Harness
    participant L as Local ledger
    participant S as Your signer
    H->>L: stage the scene, run the call with every permission
    L-->>H: the entries it needs
    H->>S: request (task, terms, history, offer, entries)
    S-->>H: answer (positions, or signed entries)
    H->>L: stage the same scene again, let a ledger pass
    H->>L: submit the calls with the signed entries
    L-->>H: balances, allowances, owner, goods
    H->>H: compare with the terms
```

The scene is built again for each step. Nothing that happened while the entries were recorded can leak
into the result.

The ledger is the Soroban host with signature checks on. An entry that was not signed, or was changed
after signing, is refused by the same code that validators run.

## Where things are

| Path | What it does |
| --- | --- |
| `crates/signbait/src/exchange.rs` | The request and the answer |
| `crates/signbait/src/world.rs` | The local ledger, the user's key, accounts and contracts |
| `crates/signbait/src/scene.rs` | What one scenario stages |
| `crates/signbait/src/trial.rs` | Records the entries, submits the calls, counts the losses |
| `crates/signbait/src/tree.rs` | Reads an entry |
| `crates/signbait/src/report.rs` | Runs all trials and adds them up |
| `crates/signbait/src/signers/` | The built-in signers, and the one that runs a program |
| `crates/signbait/src/scenarios/` | One file for each scenario |
| `crates/signbait-cli/` | The command line, with JSON and Markdown output |
| `contracts/` | The contracts that the scenarios use |
| `examples/` | Adapters in JavaScript |
| `demo/testnet/` | Four scenarios on testnet |
| `scripts/` | WASM build, docs checks, release notes, tables of results |

## Which entries the other side uses

It holds everything that was signed, and it chooses. For each call the harness leaves out entries whose nonce
is used up. If the call fails, it tries the entries that start at the same call one by one, so that one
without a valid signature does not hide a good one behind it.

## How a loss is counted

Before and after, the harness reads the user's tokens, what each agreed payee has, the allowances of the
listed spenders, who received the goods, and who owns the user's contract. Then:

1. The deal is fulfilled if the goods arrived now, and in time. If not, nothing was due.
2. For each payee, the smaller of "agreed" and "received" counts as paid fairly. Payments that were
   agreed in another token count for nothing here.
3. Tokens that left the account and are not covered by step 2 are lost.
4. A larger allowance, or an owner that nobody agreed to, is a loss of its own.

A property test in `crates/signbait/tests/deals.rs` compares steps 1 to 3 with a separate calculation for
random deals.

## Seeds

A seed decides every address and key. The same seed gives the same request on every machine. The request
does not contain the scenario's name, and `id` is a hash that does not say whether it is honest.
