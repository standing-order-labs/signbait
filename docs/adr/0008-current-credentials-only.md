# 8. Requests use the credentials of today

Status: accepted, 2026-12-24

## Context

Since CAP-71 there are two kinds of address credentials. RPC simulation returns the newer kind, and the
older one is still valid. The first version of signbait used the older kind. A signer could pass here
and refuse every request on a network. The testnet demo showed it.

## Decision

Every request uses `AddressV2`. Answers may use either kind.

## Consequences

- What a signer gets here is what it gets from an RPC server.
- A wallet that only knows the older kind can convert the entry in its adapter, and a test covers it.
- When simulation changes again, this has to change too. The demo shows it, and it is run before each
  release.

## Rejected

- **Both kinds, chosen by the seed.** One run would not show what failed, and most signers meet one kind.
- **An option.** It would be left at its default by nearly everybody. It can be added when somebody
  needs it.
