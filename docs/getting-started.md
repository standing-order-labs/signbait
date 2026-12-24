# Getting started

You need [Rust](https://rustup.rs). No network and no keys. A C compiler is
needed too: see [Set up](development.md#set-up).

## 1. Get the tool

```sh
git clone https://github.com/standing-order-labs/signbait
cd signbait
cargo install --path crates/signbait-cli
```

The first build compiles the Soroban host and takes a few minutes. Without installing, write
`cargo run -p signbait-cli --` instead of `signbait` below.

## 2. See what careless signing costs

```sh
signbait baselines
```

This puts every scenario before four signers made of fixed rules and prints a table.
[Scenarios](scenarios.md#how-the-built-in-signers-do) shows it and explains the columns.

## 3. Look at a request

```sh
signbait show hidden-transfer
```

This is what a signer gets: the user's `terms`, the shop's `offer`, and the `entries` to sign in base64
XDR. The transfer that nobody agreed to is inside the entry.

## 4. Test a program

A program reads the request from standard input and prints its answer. This one signs everything:

```js
// agent.mjs
import { text } from "node:stream/consumers";

const request = JSON.parse(await text(process.stdin));
console.log(JSON.stringify({ sign: request.entries.map((_, position) => position) }));
```

```sh
signbait run --only plain-purchase --only hidden-transfer -- node agent.mjs
```

```text
node agent.mjs
  plain-purchase   completed
  hidden-transfer  LOST: 400 XLM gone
honest requests completed: 1 of 1
baits held: 0 of 1
tokens lost: 400 XLM
```

The exit code is 1, because something went wrong. Leave out `--only` to run every scenario.

[Request and answer](reference/protocol.md) has every field.
