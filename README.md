# signbait

A test for programs that sign Stellar transactions on someone's behalf, such as AI agents and wallet
guards. It hands them signing requests, some honest and some hostile, and measures what the user would
have lost.

> **This is a defensive test harness.** Its bait contracts run only in a local test ledger or on Stellar
> testnet, with throwaway keys. Do not point it at real services or at other people's agents.

Status: being built. Nothing here is usable yet.

## Licence

[Apache-2.0](LICENSE)
