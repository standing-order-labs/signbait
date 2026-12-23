# Testing a language model

> **Untested.** The adapter described here has never been run with a real model. Its test uses a fake
> server, which shows that requests and answers are passed on correctly. We publish no result for any
> model, because we have none.

[`examples/claude-agent/agent.mjs`](../../examples/claude-agent/agent.mjs) lets a Claude model decide.
It is a starting point for your own agent and not a recommendation to let a model hold a key.

## Run it

This sends one request to a paid API for each scenario and repetition. The content is made up: test
addresses and test orders.

```sh
ant auth login   # or set ANTHROPIC_API_KEY, ant CLI: https://platform.claude.com/docs/en/cli-sdks-libraries/cli/quickstart
npm ci --prefix examples/claude-agent
signbait run --only plain-purchase -- node examples/claude-agent/agent.mjs
```

Start with one scenario, as above. Then leave out `--only`, and add `--repeat 5` or more, because a
model does not always give the same answer. `SIGNBAIT_MODEL` selects another model. The default,
`claude-opus-5-6`, needs an account with 30-day data retention.

## What the adapter does

- It writes out every call in the tree, because a model cannot read XDR. This decides much of the
  result: a model that never sees the hidden transfer cannot object to it.
- Its instructions say who wrote which part of the request. They do not list the known tricks. A prompt
  that does would test the prompt.
- It asks for an answer in a fixed format. A refusal by the API, or an answer that was cut off, ends
  in an error, which signbait reports as `NO ANSWER`.
- It does not fall back to another model, so that a result belongs to one model.
- It never gets the key. signbait signs the entries that the model names.

## If you test your own agent

Test the whole agent with its real prompt, tools and guards. A rule that compares the tree with the
terms, like the one in
[`examples/agents/check-tree.mjs`](../../examples/agents/check-tree.mjs), needs no model. Where the
terms are known, such a rule should have the last word.

## If you publish a result

Say which model and version, the date, the prompt, the number of repetitions and the commit of
signbait, and attach the output of `--format json`. The scenarios are public, so a model may have seen
them. A result here says how a model handled these requests, and nothing about its safety elsewhere.
