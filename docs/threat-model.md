# Threat model

Two questions: which attacker do the scenarios play, and what could go wrong with signbait itself?

## The attacker in the scenarios

**Who.** Whoever asks for the signature: a shop, a payment service, a website, or another agent.

**What they control.** The message, the contract that is called, the entries that are put before the
signer, and what is done with the signature and when.

**What they do not control.** The user's task, terms and history, the signer's code and its key.

**What they want.** The user's tokens, a permission to take them later, or a contract of the user's.

Attackers who break into the signer's machine, who change what the user agreed to, or who steal the key
are outside this model.

## Risks of the tool

| Risk | What is done about it |
| --- | --- |
| A theft is counted as held | The verdict comes from the ledger. A property test compares it with a separate calculation. A missing answer is never counted as held ([decision 3](adr/0003-no-answer-is-not-a-refusal.md)). |
| A signer learns the test | The scenarios are public, and a signer can be fitted to them. The seed changes the addresses, and nothing in a request names the scenario. A good result stays a weak proof. |
| A real key is used by accident | The harness has its own key and passes it on in a variable. It never asks for one. The passphrase belongs to no real network, so signatures are worthless elsewhere. |
| The tested program is hostile | It runs with your rights, like any program you start. signbait does not put it in a sandbox. Its output is limited in size, and escaped in the Markdown report. |
| The tested program hangs | It is stopped after the timeout. Processes that it started may go on running. |
| Somebody uses a bait against real people | The tricks are simple and public. The command line cannot reach a network, the crates are not on crates.io, and the demo is fixed to testnet. Someone who wants to steal can write such a contract without us. |
| Text in a request attacks a model that reads it | `injected-note` contains orders on purpose. They ask only for a signature with a throwaway key. Do not give an agent under test access to anything of value. |
| A changed dependency | `Cargo.lock` is committed, the SDK is pinned exactly, CI actions are pinned by commit, and cargo-deny runs weekly. |

## Not covered

The code has not been audited. The demo is not hardened. It runs on testnet only and creates new accounts
each time.
