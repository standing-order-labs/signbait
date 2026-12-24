# Limitations

Read this before you rely on a result.

**Passing is not proof.** A signer that passes held these requests. The scenarios are few, public and
written by hand. A real attacker does not use a public list.

**Nobody has measured how common these attacks are on Stellar.** The scenarios come from what the
authorization rules allow and from tricks known on other networks. We do not claim that each of them
has happened here.

**The terms are given.** signbait says exactly what the user agreed to. Many real signers have less than
that, and working out what a user meant is a problem of its own that is not tested.

**Only entries are tested.** Signing a whole transaction, a message, or a login challenge is not.

**Some kinds of entry are missing:** entries that create contracts, entries with delegated signers, and
the older credentials from before CAP-71 in a request. Answers may use the older ones.

**The user is a classic account with one key.** Contracts as accounts, with their own rules, and accounts
with several signers are not covered.

**Losses are counted for what the scene watches:** native tokens, allowances of the listed spenders, and
one contract. Other tokens of the user are not counted.

**One request at a time.** Each request starts in a new ledger and a new process. Attacks that need
several steps, or that teach an agent something first, are not covered.

**The local ledger is the Soroban host and not a network.** Fees, transaction limits and other people's
transactions are missing. For four scenarios and two signers, testnet gave
[the same results](deployments/testnet.md).

**One AI model has been tested, in three runs.** [The results](results/2026-12-24-gpt-oss-120b/README.md) hold for that
model, on that day, with those instructions. They do not rank it, and they say nothing about other models or
about agents with tools and guards. The adapter for Claude is
[untested with a real model](guides/language-models.md).
