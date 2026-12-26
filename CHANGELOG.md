# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[docs/releasing.md](docs/releasing.md).

## Unreleased

### Added

- Deterministic generated signing requests, with seeded deals, tricks, messages and call orders.
- A `generate` command to test a signer against generated requests.

## 0.1.1 - 2026-12-24

This version repairs two mistakes that could make an unsafe signer look safe.

**Which results of 0.1.0 could be wrong:** a bait could be reported as `held` although the user would have lost
something, in these cases:

- The signer returned entries in `signed`, and an entry without a valid signature stood before a valid one for
  the same call. **This could happen with every built-in bait.** We tried it with the unsigned entry and the
  signed one together, and all 15 baits were reported as `held`.
- A scenario of your own asked for the same call two times, and the signer signed both.
- A scenario of your own left an allowance to somebody whom `Scene::spenders` did not list.

If one of these fits, run your tests again. Results of signers that name positions in `sign` were right for all
built-in scenarios. The published results for `openai/gpt-oss-120b` are of that kind. We judged the 57 saved
answers again with this version, and every outcome and loss stayed the same.

### Fixed

- The other side now uses the signed entries that serve it best. An entry that is used up or not valid does not
  get in the way of another one ([#45](https://github.com/standing-order-labs/signbait/issues/45)).
- Every allowance over the user's native tokens is counted, whoever has it. `Scene::spenders` stays and is not
  needed any more ([#46](https://github.com/standing-order-labs/signbait/issues/46)).
- `tree-check` and `examples/agents/check-tree.mjs` signed every entry for the agreed call, so a shop could
  charge two times. They now sign one. If you copied the example, copy this change too.
- When the Claude adapter failed, the report showed the version of Node.js. It now shows the cause.

### Added

- An optional adapter for models on Groq, which stays within the limits of a free account.
- [Three runs](docs/results/2026-12-24-gpt-oss-120b/README.md) with `openai/gpt-oss-120b`, with the raw reports.
- `scripts/count-answers.mjs` counts wrong signatures, refusals and failed requests in JSON reports.

The 19 scenarios are the same as in 0.1.0.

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
