# 7. The tool cannot reach a network

Status: accepted, 2026-12-24

## Context

The scenarios could also be run on a public network, against signers that are live. It would be easy to
build and easy to misuse.

## Decision

The library and the command line have no code to send anything. The testnet demo is a separate script. It
uses one fixed network and accounts that it creates itself. The crates are not published on crates.io.

## Consequences

- signbait cannot be pointed at somebody else's service.
- Testing a live service needs an adapter, which its owner can write.
- Installing takes a build from the repository or a file from a release.

## Rejected

- **A `--network` option.** Useful for a few, and the first thing that somebody with bad intentions
  would look for.
