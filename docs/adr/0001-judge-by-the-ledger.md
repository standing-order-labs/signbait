# 1. Judge by what is left in the ledger

Status: accepted, 2026-12-24

## Context

An answer could be compared with the right answer. Or it could be carried out, and the result examined.

## Decision

signbait signs what the signer agreed to, submits it to a Soroban host, and compares what the user has
with what the terms allow.

## Consequences

- A signer may solve a request in a way that nobody thought of, for example by signing with an earlier
  expiration. It is right if the user lost nothing.
- A mistake in a scenario shows itself. A bait that costs nothing fails its own test.
- It is slower than comparing answers, and still takes well under a second for each request.

## Rejected

- **A list of right answers.** It would repeat the author's opinion, and signed entries cannot be
  compared with a list.
- **Asking a language model to judge.** The result would depend on the model, and nobody could check it.
