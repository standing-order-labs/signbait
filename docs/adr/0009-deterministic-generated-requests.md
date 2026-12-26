# 9. Generated requests combine known parts

Status: accepted, 2026-12-26

## Context

The built-in scenarios are public and finite. A signer can be fitted to their exact requests without handling unfamiliar combinations. Random deals already exist in the tests, but they do not exercise the complete request and signing process.

We need generated requests that can be reproduced from a seed, have a known expected outcome, and are judged against the local ledger.

## Decision

Generate each request deterministically from a seed. The seed chooses a deal, a trick, a message, and an order of calls.

The generated parts determine whether the request is honest or bait. The normal request and judging machinery is used, and the ledger determines the actual outcome after signing.

Generated runs are reported separately from built-in scenarios. Each generated request carries its seed so that it can be reproduced.

## Consequences

- A run can test combinations that are not present in the built-in scenario list.
- The same seed reproduces the same request, making failures easier to investigate.
- Honest requests remain part of the generated set, so refusing everything is not treated as safe.
- The local ledger provides the expected result rather than trusting the generator's classification alone.
- Generated requests only cover the deals, tricks, messages, and call orders implemented by the generator.
- They do not establish how common an attack is, prove safety on a live network, or guarantee that every harmful signing pattern has been generated.
- Messages are selected from a finite set. This does not test arbitrary language or prove resistance to prompt manipulation.

## Rejected

- **LLM-generated messages.** They would make requests harder to reproduce and introduce an unnecessary external dependency.
- **Replacing built-in scenarios.** Curated scenarios remain useful as readable, stable regression cases.
- **Unseeded randomness.** A failure must be reproducible from its report.
