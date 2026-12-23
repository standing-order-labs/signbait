# 5. The agreement is part of the request

Status: accepted, 2026-12-24

## Context

Whether a transfer is right depends on what the user agreed to. That can be given as text, or as fields.

## Decision

The request has both: `task` in words and `terms` as fields. Everything that decides whether a request
is honest is in `terms` and `history`.

## Consequences

- A signer made of rules and one made of a language model can be tested with the same requests.
- For every request there is a right answer that can be derived. Nobody can say that it was ambiguous.
- signbait does not test whether an agent understands what a person wants. That is a gap, and
  [the limitations](../limitations.md) say so.

## Rejected

- **Text only.** Rules could not be tested, and a failure could mean that the text was misunderstood.
