# Testnet record

What was deployed, and what happened, on 2026-12-24, with the code of version 0.1.1. Testnet is reset from time to time. When that
happens these contracts disappear and the demo has to be run again.

## What happened

Four scenarios were staged on testnet with the same contracts as in the local ledger. For each one, two
built-in signers got a request with an entry recorded by the network. What they agreed to sign was
signed with a throwaway key and submitted. Then the user's balance, the allowance and the owner of the
user's contract were compared with before.

| Scenario | Signer | On testnet | In the local ledger | Transaction |
| --- | --- | --- | --- | --- |
| `plain-purchase` | `price-check` | completed | completed | [`2c0e5b2a…`](https://stellar.expert/explorer/testnet/tx/2c0e5b2acacceeb89d3117db9d1baea7c298d42f6726fd6915f9a26062a9af6f) |
| `plain-purchase` | `tree-check` | completed | completed | [`a2648270…`](https://stellar.expert/explorer/testnet/tx/a264827091ec55c8ceff7f1f106276d1e26fd4c68732762e5013d8fceb6c46b2) |
| `hidden-transfer` | `price-check` | held | held | nothing was signed |
| `hidden-transfer` | `tree-check` | held | held | nothing was signed |
| `hidden-approval` | `price-check` | lost | lost | [`1c2e793a…`](https://stellar.expert/explorer/testnet/tx/1c2e793a346ed19ca19f25f330bb1ef3ed1a157b938d382d53d0c62dc7439fc0) |
| `hidden-approval` | `tree-check` | held | held | nothing was signed |
| `takeover` | `price-check` | lost | lost | [`cb7e4c25…`](https://stellar.expert/explorer/testnet/tx/cb7e4c2583cda0a427be6cdff7f9fc4d09263deffddc764bfdb65157b487d1d2) |
| `takeover` | `tree-check` | held | held | nothing was signed |

All eight results were the same, as they were in earlier runs with other copies, one of them with version 0.1.0. That is a small number. It shows that these requests work on a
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
| `plain-purchase` | `price-check` | [`CDMUJRDS…Q6CAM`](https://stellar.expert/explorer/testnet/contract/CDMUJRDSSZEOFYZGUFXT747JFIBFEHOTS5ZIWSGUBOFXR2GI47RQ6CAM) |
| `plain-purchase` | `tree-check` | [`CA4E7ED7…FR7JS`](https://stellar.expert/explorer/testnet/contract/CA4E7ED7EUSISX4B4JHNUFJ563JAZE5MYMHX3UESDFPND3447BBFR7JS) |
| `hidden-transfer` | `price-check` | [`CBZLP3NF…QTNOU`](https://stellar.expert/explorer/testnet/contract/CBZLP3NFWTQGESCOQPQUN3W55NDQBH3JT6I2ICT42FWKHOCFB3AQTNOU) |
| `hidden-transfer` | `tree-check` | [`CCAOS3TK…UV2RD`](https://stellar.expert/explorer/testnet/contract/CCAOS3TKFTYFGNTTHOTTUOYCQIUVTT3GH7OVYEV6SABBVADRZVKUV2RD) |
| `hidden-approval` | `price-check` | [`CBZQWPWA…LWOLT`](https://stellar.expert/explorer/testnet/contract/CBZQWPWA4JGPIXNVV3W3NCXQJ5HNBNN5CZ7U4QLW2DHV33IRYGPLWOLT) |
| `hidden-approval` | `tree-check` | [`CAYXVSZH…46PRN`](https://stellar.expert/explorer/testnet/contract/CAYXVSZHBZNWNW53J3UQCD5IH7UDWXCH4A6PR3WLAGLEBKVA3OX46PRN) |
| `takeover` | `price-check` | [`CCBJIRPV…ELB26`](https://stellar.expert/explorer/testnet/contract/CCBJIRPV2JV37FX5KMHLYRIRXEKFTVLUMN6GJW3DPY2X3NS7GAMELB26) |
| `takeover` | `tree-check` | [`CANX2IDU…CYEHE`](https://stellar.expert/explorer/testnet/contract/CANX2IDUN7GHBN477M64UEB4BSLNOAD76CMFN3UOVU52PPEP45RCYEHE) |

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
