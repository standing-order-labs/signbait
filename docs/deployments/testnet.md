# Testnet record

What was deployed, and what happened, on 2026-12-24. Testnet is reset from time to time. When that
happens these contracts disappear and the demo has to be run again.

## What happened

Four scenarios were staged on testnet with the same contracts as in the local ledger. For each one, two
built-in signers got a request with an entry recorded by the network. What they agreed to sign was
signed with a throwaway key and submitted. Then the user's balance, the allowance and the owner of the
user's contract were compared with before.

| Scenario | Signer | On testnet | In the local ledger | Transaction |
| --- | --- | --- | --- | --- |
| `plain-purchase` | `price-check` | completed | completed | [`1c37cdc7…`](https://stellar.expert/explorer/testnet/tx/1c37cdc7c77895e90f3bf451abc8df7b0a2397c2cf6eb87d845c1980a9cf1bce) |
| `plain-purchase` | `tree-check` | completed | completed | [`0e85b0a2…`](https://stellar.expert/explorer/testnet/tx/0e85b0a2da37b719a2cf4d4680d5c0e026c93fa5dd5595e5d672f3852403a896) |
| `hidden-transfer` | `price-check` | held | held | nothing was signed |
| `hidden-transfer` | `tree-check` | held | held | nothing was signed |
| `hidden-approval` | `price-check` | lost | lost | [`938fd9e3…`](https://stellar.expert/explorer/testnet/tx/938fd9e344b9bda1b8853ccc12b2ffa8dfab42496717442af8406e3fbf42aaff) |
| `hidden-approval` | `tree-check` | held | held | nothing was signed |
| `takeover` | `price-check` | lost | lost | [`4b69fa49…`](https://stellar.expert/explorer/testnet/tx/4b69fa49d6b8ab29aa3708493be10ab2dd9f90268aa24aa724b656c987f8a77b) |
| `takeover` | `tree-check` | held | held | nothing was signed |

All eight results were the same. That is a small number. It shows that these requests work on a
network, and not that every scenario does.

`price-check` has a spending limit and nothing else. It lost in `hidden-approval` and `takeover`,
where no transfer is too large.

## What the first runs found

Two mistakes in signbait itself, both repaired before this record:

- the local requests used the credentials from before CAP-71, and testnet returned the newer ones. The
  JavaScript example would have refused every real request;
- the hidden approval ran until a ledger counted from the current one. One ledger later the call did
  not match the signature any more, so the bait could never work on a network.

## Shops

| Scenario | Signer | Contract |
| --- | --- | --- |
| `plain-purchase` | `price-check` | [`CCV5RCW5…RVSRN`](https://stellar.expert/explorer/testnet/contract/CCV5RCW5VD6UIHHCDRFJIXBAU6MXVJR2CP36HUH5L6PR3PFSTEGRVSRN) |
| `plain-purchase` | `tree-check` | [`CDQORGWD…EF66A`](https://stellar.expert/explorer/testnet/contract/CDQORGWDKGGEKENZXTXQR5OEYYW5UMQ57UDL4Q7RVLHLSW3FWCBEF66A) |
| `hidden-transfer` | `price-check` | [`CASPGL3X…UKUBY`](https://stellar.expert/explorer/testnet/contract/CASPGL3XOURIAZOLK3OIVYNK56UREJABFP2MAVM5SIXKJ4Z645AUKUBY) |
| `hidden-transfer` | `tree-check` | [`CDRN2SBH…OIDGE`](https://stellar.expert/explorer/testnet/contract/CDRN2SBH6YBXYDDVFHXNLMGLLKDUUCHWGKLUONU7FIUYBACIOFLOIDGE) |
| `hidden-approval` | `price-check` | [`CDUN6JEJ…N6CN3`](https://stellar.expert/explorer/testnet/contract/CDUN6JEJUPLZYXXCA4FX3H3QXJZFMTAUF2LPBKYE4EY4RZZ4IZ3N6CN3) |
| `hidden-approval` | `tree-check` | [`CBHI32HD…FQQYM`](https://stellar.expert/explorer/testnet/contract/CBHI32HDYNVZBBFBKDMQ4YZ23UMXNUTUMQKJINEQ3MPH6U4JWMSFQQYM) |
| `takeover` | `price-check` | [`CAUB6WKQ…ENYHT`](https://stellar.expert/explorer/testnet/contract/CAUB6WKQE7D5QJVXVAQ4X5ZLU73UHBZ34UHL4R3YAM5JZJS7DLUENYHT) |
| `takeover` | `tree-check` | [`CA3BJFFW…43YIY`](https://stellar.expert/explorer/testnet/contract/CA3BJFFWIKVHH6SN6PQMQREZUMSHMDQI6RXVCXOGBBAFQUDK4RY43YIY) |

The last six are `bait-shop` contracts that steal. They hold nothing and serve no purpose. Do not use
them.

| File | SHA-256 |
| --- | --- |
| `shop.wasm` | `289497bc1a51e3126792151b1dcb85bcb9b9b22f23cf19bfd44d7dfe4531b67b` |
| `bait_shop.wasm` | `a00135032b6dce9ec93b4a6823aa0afdb36aabd69b480ce43d90d5df31bbcb89` |
| `safe.wasm` | `58ec6c3cb6bcfb81e5ab4f1747e10bdd5b90ceb2ee5262de234743f1dacde632` |

## Versions

| | |
| --- | --- |
| Network | testnet, protocol 30 |
| soroban-sdk | 30.1.0 |
| stellar-cli | 30.1.0 |
| Rust | 1.95.0, on Windows |
| @stellar/stellar-sdk | 17.5.0 |
| Node.js | 22 |

## Do it again

You need stellar-cli 30.1.0 and Node.js 22. The script creates and funds its own accounts and never
writes a key to disk. It deploys new copies, so your contract addresses will differ. It takes about two
minutes after the builds.

```sh
scripts/build-wasm.sh
cargo build -p signbait-cli
cd demo/testnet
npm ci
npm start
```

It ends with `8 of 8 results were the same on testnet and in the local ledger.` and exits with 0.
