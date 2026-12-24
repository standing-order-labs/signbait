# Questions

**Does it work with my wallet or agent?**
If you can write a program that reads JSON and prints JSON, yes. The language does not matter. See
[Testing your signer](guides/testing-your-signer.md).

**Does it use real money or a real network?**
No. Everything runs in memory with a key that anyone can compute. Only the demo uses a network, and that
is testnet.

**Which AI model is the safest?**
We do not know, and signbait does not rank them. We have [three runs of one model](results/2026-12-24-gpt-oss-120b/README.md).
[The guide](guides/language-models.md) says how to test another and what to write down.

**Is it an attack tool?**
It is a test for your own signer. The tricks are simple, and the rules they use are public. What it adds
is a way to notice that you fall for them. It cannot sign with a real key or reach a network, and
[SECURITY.md](https://github.com/standing-order-labs/signbait/blob/main/SECURITY.md) says what it must
not be used for.

**Does simulating the transaction protect me?**
It helps, if you compare everything that changes. An allowance or a new owner changes no balance. A
signature that is used later, or without the purchase, does something else than what was simulated.

**My signer refuses everything and holds every bait. Is that good?**
No. It fails the honest requests, and the run exits with 1.

**Why does `tree-check` pass everything?**
It was written with these scenarios in view. It shows that each of them can be held by looking at the
entry and the terms. It is not a proof for others.

**Can I copy `tree-check` into my product?**
The licence allows it. It knows two kinds of deal, a purchase and a handover. Yours are different, so
take the method: compare every call in the tree with what was agreed, and refuse what is left over.

**Can I add scenarios that nobody else sees?**
Yes. Keep them in your own repository and use the library:
[Writing a scenario](guides/own-scenarios.md).

**How is this different from strayauth?**
[strayauth](https://github.com/standing-order-labs/strayauth) tests contracts: does this contract ask for
signatures that can be misused? signbait tests signers: does this program sign what it should not?
