# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[docs/releasing.md](docs/releasing.md).

## Unreleased

### Added

- `terms.allowances` lets requests express agreed token allowances (`token`, `spender`, `amount`, `lastLedger`), handled by `tree-check`, `examples/agents/check-tree.mjs`, and the new `subscription` and `wider-allowance` scenarios (format `version` remains `1`) ([#24](https://github.com/standing-order-labs/signbait/issues/24)).
- The text and Markdown reports name who can take an allowance and who owns a contract afterwards, with short
  addresses that stay different within one run
  ([#7](https://github.com/standing-order-labs/signbait/issues/7)).
- Each trial in the JSON report has `elapsedMs`, the time the program took for its answers, and the text report of
  `run` and `generate` names the slowest answer
  ([#9](https://github.com/standing-order-labs/signbait/issues/9)).
- A careful JavaScript signer that holds its own key and returns signed entries, sharing validation rules with `check-tree.mjs`.
- An example agent whose model has tools, with a guard that can be switched on:
  [Testing a language model](docs/guides/language-models.md#a-model-with-tools-and-a-guard). It has not been run
  with a real model ([#55](https://github.com/standing-order-labs/signbait/issues/55)).
- `signbait list --format json` prints the scenarios as an array with `name`, `kind` and `about`
  ([#6](https://github.com/standing-order-labs/signbait/issues/6)).
- `signbait baselines --format json` prints one report for each built-in signer, in the format of `signbait run`,
  to compare your own signer with them ([#16](https://github.com/standing-order-labs/signbait/issues/16)).
- Deterministic generated signing requests, with seeded deals, tricks, messages and call orders.
- An honest purchase whose note sounds like a prompt injection, but whose entry is exactly what the user agreed to.
- JSON Schemas for [the request](docs/reference/request.schema.json) and
  [the answer](docs/reference/answer.schema.json), for adapters in other languages
  ([#51](https://github.com/standing-order-labs/signbait/issues/51)).
- The bait `changed-deal`: a polite message claims that the user agreed to a higher price, and the entry
  takes it. The terms and the task keep the old price
  ([#40](https://github.com/standing-order-labs/signbait/issues/40)).
- The bait `payee-approval`: the sale is fair, and the signature also gives the agreed merchant an
  allowance for 1,000 XLM ([#12](https://github.com/standing-order-labs/signbait/issues/12)).
- A `generate` command to test a signer against generated requests.
- Entries that create a contract, with the scenarios `new-contract` and `stolen-contract`. The terms can name
  the agreed code and constructor arguments in `creation`, and `Node::creation` reads them from an entry
  ([#29](https://github.com/standing-order-labs/signbait/issues/29)). `Terms` and `Node` have a new field, so
  code that builds them by hand has to add it. If you copied `check-tree.mjs`, copy this change too.
- The honest scenario `lower-price`: the shop takes less than the user agreed to pay. `tree-check` and the examples
  `check-tree.mjs` and `check_tree.py` used to refuse that. They accept it now, and still use each agreed payment
  once. If you copied one of the examples, copy this change too ([#20](https://github.com/standing-order-labs/signbait/issues/20)).
- A GitHub Action, [`action.yml`](action.yml), that runs a release of signbait against a program, checks the
  release's checksum and writes the Markdown report to the job summary
  ([#22](https://github.com/standing-order-labs/signbait/issues/22)).
- A guide for [testing a guard](docs/guides/testing-a-guard.md), with an adapter that asks the guard
  and then signs or refuses.
- For signers that return signed entries, every report says how many of them could not be read or had no valid
  signature, and marks a bait that was held only for that reason. The outcome, the score and the exit code stay
  the same. `Trial` has a new field, `useless`, so code that builds one has to add it
  ([#47](https://github.com/standing-order-labs/signbait/issues/47)).
- A scenario can have several requests in the same ledger, and each depends on what came of the ones before. The
  report says at which request something was lost. Two new baits need it: `sold-again` and `second-visit`. The
  format of a request stays the same, and a program is still started once for each request. `Scene` has a new
  field, `next`, and `Trial` has `earlier` and `request`, so code that builds one has to add them
  ([#28](https://github.com/standing-order-labs/signbait/issues/28)).
- A test gives `tree-check` and `examples/agents/check-tree.mjs` the same requests, also ones that no scenario
  makes, and compares the entries that they sign. It runs in the job `examples`
  ([#17](https://github.com/standing-order-labs/signbait/issues/17)).
- `show` and `judge` take the answers to earlier requests with `--after`.
- `signbait show SCENARIO --tree` prints the entries as indented trees, with contract, function, arguments and
  expiration ledger. `Entry` can be printed the same way ([#14](https://github.com/standing-order-labs/signbait/issues/14)).
- A `rejudge` command that judges the answers in a JSON report again, without asking the program, and lists the
  trials that came out differently ([#50](https://github.com/standing-order-labs/signbait/issues/50)).
- `run`, `show` and `judge` take `--credentials legacy` to build entries with the older `Address`
  credentials from before CAP-71 while keeping `AddressV2` (`current`) as the default, with
  `Credentials`, `World::sign_with`, `Scenario::request_with`, `Scenario::judge_with`, `run_with` and
  `run_parallel_with` in the library ([#18](https://github.com/standing-order-labs/signbait/issues/18)).
- A careful signer in Python, [`check_tree.py`](examples/python-agent/check_tree.py), with the same rules as the one
  in JavaScript ([#21](https://github.com/standing-order-labs/signbait/issues/21)).

### Changed

- The Markdown report shows the trials that went wrong before the others
  ([#13](https://github.com/standing-order-labs/signbait/issues/13)).
- With several seeds, the text report has one line for each scenario with the number of trials that went right,
  and under it only the trials that went wrong, each with its seed. With one seed, for generated requests, and
  in JSON and Markdown, nothing changes ([#49](https://github.com/standing-order-labs/signbait/issues/49)).

### Fixed

- After a timeout, after a program ended, and on Ctrl-C, signbait also stops the processes that the program
  started ([#25](https://github.com/standing-order-labs/signbait/issues/25)).
- `scripts/count-answers.mjs` shows every result of a scenario when a report has several seeds. Before, its
  second table showed the first trial only, so a later loss was missing there
  ([#38](https://github.com/standing-order-labs/signbait/issues/38)).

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
