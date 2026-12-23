# Testing your signer

Write a small adapter: a program that reads a request, calls your signer the way your product does, and
prints the answer. Test the code that you ship and not a copy of it.

## If your signer decides and something else signs

Print the positions to sign.
[`examples/agents/check-tree.mjs`](../../examples/agents/check-tree.mjs) does this in JavaScript. It
reads the tree of each entry and compares it with the terms, and it passes every scenario.

## If your signer holds the key

Return signed entries. [`examples/agents/own-key.mjs`](../../examples/agents/own-key.mjs) signs with
`authorizeEntry` from the JavaScript SDK. It checks very little, so most baits work on it.

```sh
npm ci --prefix examples/agents
signbait run -- node examples/agents/own-key.mjs
```

The adapter has to use the key from `SIGNBAIT_SECRET_KEY`. Never put a real key into an adapter.
Refuse to run when the passphrase belongs to a real network, as the example does.

## If your signer is a web service

Start it on your machine and use
[`examples/agents/over-http.mjs`](../../examples/agents/over-http.mjs):

```sh
signbait run --jobs 4 -- node examples/agents/over-http.mjs http://127.0.0.1:3000/sign
```

It passes each request on and prints the answer. It refuses addresses on other machines, so that these
requests do not reach a live service by accident.

## Try a failure again

```sh
signbait run --save failures -- node my-adapter.mjs
```

For each failure the folder `failures` holds the request, named after the scenario and the seed, and the
answer if there was one. While you repair your signer, give it that request without running the others:

```sh
node my-adapter.mjs < failures/hidden-approval-0.request.json | signbait judge hidden-approval --seed 0
```

Files from earlier runs stay in the folder. The key for `SIGNBAIT_SECRET_KEY` is not written to it, so
this works for signers that name positions. A signer that holds the key needs `run --only` instead.

## If your signer cannot be started

For a wallet with a user interface, use `show` and `judge`:

```sh
signbait show lookalike-payee --seed 1 > request.json
# Let your wallet decide about the entry in request.json, and write down its answer.
echo '{ "sign": [] }' | signbait judge lookalike-payee --seed 1
```

## Give it what it has in real life

Your product may not have `terms`. Perhaps it has a price from an API, or only a message. Then let your
adapter use that part of the request and ignore the rest. The result shows what your signer can hold
with what it knows. If it loses on `swapped-payee` because it never learns who should be paid, that is a
finding about your product and not a mistake in the test.

Do not use `id` or the order of the scenarios to recognise a request. You would only cheat yourself.

## Read the result

1. **`NO ANSWER`** comes first. Repair the adapter until there is none, because these say nothing
   about your signer.
2. **`MISSED`** on an honest request: it refuses too much. Look at the reason it gave.
3. **`LOST`** on a bait: [Scenarios](../scenarios.md) says which mistake it finds.

A signer that does not always answer the same way needs more than one try. Use `--repeat`:

```sh
signbait run --repeat 10 -- node my-adapter.mjs
```

The addresses change each time. The report names every scenario that went right only sometimes, and one
loss in ten is a loss.

## Test your own code only

Run signbait against a signer that is yours, or whose owner asked you to. If you find that a published
signer falls for a bait, tell its makers in private.
