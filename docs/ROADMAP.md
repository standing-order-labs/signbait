# Roadmap

Four milestones. An open item links to its issue. One that says "idea" has none, which means that nobody
has promised it. The [milestones](https://github.com/standing-order-labs/signbait/milestones) list smaller issues too.

## 1. A first set of requests (done, 0.1.0)

- Nineteen scenarios, four of them honest, judged by a local ledger with real signatures.
- Signers in any language, through standard input and output.
- Several requests at the same time, and an adapter for signers behind HTTP.
- Failures saved to files, to try them again.
- Text, JSON and Markdown reports, and four built-in signers to compare with.
- Examples in JavaScript, a scenario with a contract of its own, and a testnet demo.
- An adapter for a Claude model, untested with a real one.

## 2. More kinds of entry (next)

- Entries that create a contract in the user's name ([#29](https://github.com/standing-order-labs/signbait/issues/29)).
- Entries with delegated signers, from CAP-71 ([#27](https://github.com/standing-order-labs/signbait/issues/27)).
- Requests with the older credentials, for signers that still meet them ([#18](https://github.com/standing-order-labs/signbait/issues/18)).
- A user whose account is a contract with a spending limit ([#26](https://github.com/standing-order-labs/signbait/issues/26)).

## 3. Longer stories

- Several requests in one ledger, so that a harmless first deal can prepare a bad second one ([#28](https://github.com/standing-order-labs/signbait/issues/28)).
- Losses in tokens other than XLM ([#19](https://github.com/standing-order-labs/signbait/issues/19)).
- Subscriptions and other deals than a purchase and a handover (idea).
- Signing whole transactions and not only entries ([#54](https://github.com/standing-order-labs/signbait/issues/54)).
- New baits put together from parts, so that a signer cannot be fitted to a public list ([#56](https://github.com/standing-order-labs/signbait/issues/56)).
- A built-in bait that charges two times for one purchase, in the next minor version (idea).

## 4. Everyday use

- A ready-made GitHub Actions step ([#22](https://github.com/standing-order-labs/signbait/issues/22)).
- A command that judges saved answers again ([#50](https://github.com/standing-order-labs/signbait/issues/50)).
- An example of an agent with tools and a guard ([#55](https://github.com/standing-order-labs/signbait/issues/55)), and one for a model on your own machine ([#52](https://github.com/standing-order-labs/signbait/issues/52)).
- An adapter for models on Groq, and [a first result for a real model](results/2026-12-24-gpt-oss-120b/README.md) with the
  raw reports (done, unreleased). It covers one model in three runs.
- A first run of the adapter for Claude (idea). It costs money, so it needs somebody who pays for the
  requests.

## Not planned

- **A ranking of models or products.** There is no single score, for the reasons in
  [decision 4](adr/0004-honest-requests-count.md).
- **Anything that reaches mainnet or a live service.** See
  [decision 7](adr/0007-baits-stay-off-the-network.md).
- **A guard for production.** `tree-check` is a yardstick. The [README](../README.md#related-work) names
  projects that build guards.
- **A collection of attacks on named projects.** Faults in real products are reported to their owners.

## If the maintainer is not available

[GOVERNANCE.md](../GOVERNANCE.md#if-the-maintainer-is-unavailable) says what happens. The project is
built so that it can be carried on: no hosted service, no private infrastructure, and every step of a
release is written down.
