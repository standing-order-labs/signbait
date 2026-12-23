# 2. Test a program through standard input and output

Status: accepted, 2026-12-24

## Context

Signers are written in many languages. Some hold a key, and some only decide.

## Decision

The tested program is started once for each request. It gets JSON on standard input and prints JSON.

## Consequences

- Any language works, and no library is needed.
- No request can influence the next one.
- Starting a process costs time, and an agent that keeps a memory between requests is not tested as it
  is in real life.
- An agent behind HTTP needs an adapter of a few lines. `examples/agents/over-http.mjs` is one.

## Rejected

- **A library for each language.** Each would have to be written, released and kept up to date.
- **An HTTP server that the signer connects to.** Ports, start-up order and shutdown are hard to get
  right in CI.
- **One process for all requests.** Faster, and one crash would end the whole run.
