# 6. Real signatures with throwaway keys

Status: accepted, 2026-12-24

## Context

The SDK can switch signature checks off in tests. Then a signer that signs wrongly would still pass.

## Decision

The ledger checks every signature. The user's key is computed from the seed, so anyone can compute it.
The network passphrase belongs to no real network.

## Consequences

- Programs that sign for themselves are tested as they are, with their own library.
- A signature made for signbait cannot be used on a real network, because the passphrase is part of what
  is signed.
- The key may be printed, logged and put into bug reports.

## Rejected

- **Mocked authorization.** It cannot show that a changed entry is refused.
- **A random key for each run.** Results could not be repeated.
- **Testnet as the ledger.** Slow, sometimes unavailable, and every run would leave stealing contracts
  behind.
