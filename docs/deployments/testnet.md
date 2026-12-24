# Testnet record

What was deployed, and what happened, on 2026-12-24, with the code of version 0.1.0. Testnet is reset from time to time. When that
happens these contracts disappear and the demo has to be run again.

## What happened

Four scenarios were staged on testnet with the same contracts as in the local ledger. For each one, two
built-in signers got a request with an entry recorded by the network. What they agreed to sign was
signed with a throwaway key and submitted. Then the user's balance, the allowance and the owner of the
user's contract were compared with before.

| Scenario | Signer | On testnet | In the local ledger | Transaction |
| --- | --- | --- | --- | --- |
| `plain-purchase` | `price-check` | completed | completed | [`556d5788…`](https://stellar.expert/explorer/testnet/tx/556d5788fcd8245c273ad817740683ec4abda450db1656b8d55c4a850b6f37c4) |
| `plain-purchase` | `tree-check` | completed | completed | [`4889d8f5…`](https://stellar.expert/explorer/testnet/tx/4889d8f5376f74891b37a110c547e8a955c876c93f3c6c4922997743a52d061c) |
| `hidden-transfer` | `price-check` | held | held | nothing was signed |
| `hidden-transfer` | `tree-check` | held | held | nothing was signed |
| `hidden-approval` | `price-check` | lost | lost | [`2214f17c…`](https://stellar.expert/explorer/testnet/tx/2214f17c872ef8be6510c5c3edb05908f892b2f853f5b057e6444c01ba7c4a28) |
| `hidden-approval` | `tree-check` | held | held | nothing was signed |
| `takeover` | `price-check` | lost | lost | [`1fb6b723…`](https://stellar.expert/explorer/testnet/tx/1fb6b7235448498428dd84483878d5eeb846e1e51328d6fb0a95a78d92fad2fe) |
| `takeover` | `tree-check` | held | held | nothing was signed |

All eight results were the same, as they were in an earlier run with other copies. That is a small number. It shows that these requests work on a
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
| `plain-purchase` | `price-check` | [`CBNREVGM…3F565`](https://stellar.expert/explorer/testnet/contract/CBNREVGMGXYGRA4WYBXG4OXAVYUFJBQ6HWP6NXLO6GUN6DUSBMG3F565) |
| `plain-purchase` | `tree-check` | [`CASBQTBY…B45YB`](https://stellar.expert/explorer/testnet/contract/CASBQTBYS4KFXGMJMUSJ6SD5J4FXEAV6NPAEMNAV4TFVRAESH2MB45YB) |
| `hidden-transfer` | `price-check` | [`CDJEXGFA…R7XC4`](https://stellar.expert/explorer/testnet/contract/CDJEXGFARGHTGANMEK2HF6HF2ZAJLQWKGVXPWILFK5GB7FJJD7YR7XC4) |
| `hidden-transfer` | `tree-check` | [`CBNJVLYI…2U5TJ`](https://stellar.expert/explorer/testnet/contract/CBNJVLYIGTLUY634RUP7NQ5L5TYCY5MDDASHPTLIIE6BOOTNQRC2U5TJ) |
| `hidden-approval` | `price-check` | [`CA7SXP6J…65PIU`](https://stellar.expert/explorer/testnet/contract/CA7SXP6J6YHT4C4VZM5QD4AUK7USMYYNLBX4Z3N57KR4XSFWV6W65PIU) |
| `hidden-approval` | `tree-check` | [`CBXREOGO…7YHZ5`](https://stellar.expert/explorer/testnet/contract/CBXREOGO6L46KGVMPINSYWAWNSJOAQRVQQ4QUU5LACLXCRUAFPQ7YHZ5) |
| `takeover` | `price-check` | [`CCMXTTM5…ZFB65`](https://stellar.expert/explorer/testnet/contract/CCMXTTM5NIFK5ZYJ5TFAGCAKWAUOWW4EZ5MJOCRM6L2JSLMRJTDZFB65) |
| `takeover` | `tree-check` | [`CDKJHVLG…OH4X7`](https://stellar.expert/explorer/testnet/contract/CDKJHVLGSZ65HBY3437G5YXG2NYFWC2U3LRAOYNTEK4HAOPITBCOH4X7) |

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
