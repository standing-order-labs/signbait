# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[docs/releasing.md](docs/releasing.md).

## Unreleased

### Added

- An optional adapter for models on Groq, which stays within the limits of a free account.
- [Three runs](docs/results/2026-12-24-gpt-oss-120b/README.md) with `openai/gpt-oss-120b`, with the raw reports.
- `scripts/count-answers.mjs` counts wrong signatures, refusals and failed requests in JSON reports.

### Fixed

- When the Claude adapter failed, the report showed the version of Node.js. It now shows the cause.

## 0.1.0 - 2026-12-24

First version.

### Added

- Four honest scenarios and fifteen baits, judged by what is left in a local Soroban ledger.
- `signbait run` tests a program in any language, with repeated and parallel runs, a timeout, and reports as text,
  JSON or Markdown.
- `signbait run --save` keeps the requests and answers of failures, to try them again.
- Reports name the scenarios that a signer gets right only sometimes, and `--skip` leaves out known failures.
- `signbait show` and `signbait judge` for signers that cannot be started as a program.
- `signbait baselines` compares four built-in signers made of rules.
- Signers can name the entries to sign, or hold the key and return signed entries.
- `signbait` library, with parallel runs, for signers written in Rust and for scenarios of your own.
- Adapters in JavaScript: a careful one, one that holds its key, one for a local web service, and one for
  a Claude model that has not been run with a real model.
- Four test contracts and a testnet demo.
