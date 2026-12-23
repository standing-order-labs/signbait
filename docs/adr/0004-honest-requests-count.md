# 4. Honest requests count as much as baits

Status: accepted, 2026-12-24

## Context

A test that only contains attacks is passed by refusing everything.

## Decision

Some scenarios are honest. Several are built to look like a bait: a second transfer that was agreed, an
earlier purchase, a change of owner. Honest and hostile results are reported separately and never mixed
into one number.

## Consequences

- `refuse-all` fails, and so does a signer that refuses whatever looks unusual.
- There is no single score to compare signers by. That is on purpose: how many missed purchases are
  worth one theft is for the owner of the signer to decide.

## Rejected

- **One score with weights.** The weights would be ours, and people would quote the number without them.
