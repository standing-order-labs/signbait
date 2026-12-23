# Development

## Set up

You need [rustup](https://rustup.rs). It reads `rust-toolchain.toml` and installs Rust 1.95.0 with the
WASM target. Two more tools are needed only for some work:

| Tool | For |
| --- | --- |
| [stellar-cli](https://developers.stellar.org/docs/tools/cli/install-cli) 30.1.0 | building WASM, the testnet demo |
| Node.js 22 | the docs checker, the testnet demo |

**Linux.** Install a C compiler (`build-essential` on Debian and Ubuntu).

**Windows.** Install the Visual Studio C++ build tools. Run the scripts in Git Bash. If rustup picked
the `gnu` toolchain, `rustup set default-host x86_64-pc-windows-msvc` changes that.

## Checks

CI runs these on Linux, and the tests on Windows too. Run them before you open a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

When you touched the docs or the scripts:

```sh
node --test "scripts/*.test.mjs"
node scripts/check-docs.mjs
```

When you touched a contract:

```sh
scripts/build-wasm.sh
```

When you touched a scenario or the request format:

```sh
npm ci --prefix examples/agents
cargo run -p signbait-cli -- run -- node examples/agents/check-tree.mjs
```

## Work faster

```sh
cargo test -p signbait --test deals     # one file
cargo test -p signbait-cli              # one crate
cargo run -p signbait-cli -- baselines  # every scenario, four signers
```

## Where things go

- A new scenario: [Writing a scenario](guides/own-scenarios.md#propose-it-here) has the steps.
- A new contract: a crate under `contracts/`, its name in `scripts/build-wasm.sh`, and its rows in
  [Test contracts](reference/contracts.md).
- A test of the library through its public types: a file in `crates/signbait/tests`.

## Test snapshots

The SDK writes `test_snapshots/` folders when tests run. They are ignored by git. Do not commit them.
