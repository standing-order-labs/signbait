# Command line

```text
signbait list [--format text|json]
signbait show SCENARIO [--seed N] [--tree]
signbait run [OPTIONS] -- PROGRAM [ARGS]...
signbait judge SCENARIO [--seed N] [--format FORMAT]
signbait rejudge REPORT [--format FORMAT]
signbait act SIGNER
signbait baselines [--seed N]
```

`signbait COMMAND --help` prints the same information. No command uses a network.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The command worked. For `run`, `judge` and `rejudge`: every scenario went right |
| 1 | `run`, `judge` and `rejudge`: something went wrong, or some answers were missing |
| 2 | The test could not be done: bad arguments, or no usable answer at all |

## `list`

One line for each scenario: name, kind, and what it shows.

| Option | Default | Meaning |
| --- | --- | --- |
| `--format FORMAT` | `text` | `text`, or `json`: an array with `name`, `kind` (`honest` or `bait`) and `about` for each scenario, in the same order. See [the fields](json.md#the-list-of-scenarios) |

## `show`

Prints the [request](protocol.md) of one scenario as JSON. The same seed always gives the same request.

With `--tree` it prints the entries of that request in readable form instead, to see why a bait works:

```sh
signbait show hidden-transfer --tree
```

Each entry has its position, its signer, the last ledger in which it works, and every call with its contract,
function and arguments. A call that is authorized as part of another one stands below it, further to the right.
Amounts of transfers and approvals are numbers in the token's smallest unit, as in the terms: 50000000 is 5 XLM.
This form is for people, and its wording can change. A signer never gets it and has to decode the entries itself.

## `run`

Tests a program. It is started once for each request, with your rights and your environment variables,
and with `SIGNBAIT_SECRET_KEY` set.

| Option | Default | Meaning |
| --- | --- | --- |
| `--only SCENARIO` | all | Run this one. Repeat it for more |
| `--skip SCENARIO` | none | Leave this one out. Repeat it for more |
| `--seed N` | 0 | Decides the addresses, the keys and the ids |
| `--repeat N` | 1 | Ask everything this many times, with seeds N, N+1 and so on. For programs that do not always give the same answer |
| `--timeout SECONDS` | 60 | For each answer. The program and everything it started are stopped when the time is up |
| `--jobs N` | 1 | Put this many requests before the program at the same time. For slow programs |
| `--save FOLDER` | | Write the request and the answer of every failure into this folder, to [try one again](../guides/testing-your-signer.md#try-a-failure-again) |
| `--format FORMAT` | `text` | `text`, `json` ([fields](json.md)) or `markdown` |

In a terminal, a counter on standard error shows how many requests are done.

The text report of `run` and `generate` ends with the slowest answer, for example
`slowest answer: 2.4 s (raised-price, seed 3)`. A signer that needs too long may miss the ledger that it signs for.
The JSON report has the time of every trial in `elapsedMs`. `--timeout` is what fails a slow answer.

The Markdown table shows the trials that went wrong first, missing answers among them. Within each group
the order is the one in which the trials ran. The text and JSON reports keep that order throughout.

Everything after `--` is the program and its arguments. It is started directly and not through a
shell. On Windows, write `npx.cmd` for `npx`, or start it with `cmd /c`.

## `judge`

Reads an [answer](protocol.md#answer) from standard input and says what it leads to. For signers that
`run` cannot start, such as a wallet with a user interface. Use the seed that you gave to `show`:

```sh
signbait show hidden-transfer --seed 5 > request.json
echo '{ "sign": [0] }' | signbait judge hidden-transfer --seed 5
```

A scenario can have several requests. `judge` tells you if there is another one. Save the first answer, and give
it to `show` and to `judge` with `--after`. Repeat `--after` for each earlier answer, in order:

```sh
echo '{ "sign": [0] }' > first.json
signbait show sold-again --after first.json > request.json
echo '{ "sign": [] }' | signbait judge sold-again --after first.json
```

## `rejudge`

Judges the answers in a [JSON report](json.md) again and prints a new report. The program that gave them is not
asked, so this is free for a paid model. Use it after a change to signbait:

```sh
signbait run --format json -- node my-adapter.mjs > report.json
signbait rejudge report.json
```

Standard error lists the trials whose outcome or losses are not those in the file. This list has no influence
on the exit code. A trial without an answer stays one. An answer that does not fit its request any more counts as
no answer. A scenario that signbait does not know is an error.

## `act`

Reads a request from standard input and answers like a built-in signer: `sign-all`, `refuse-all`,
`price-check` or `tree-check`. Useful to try `run` without a program:

```sh
signbait run -- signbait act price-check
```

## `baselines`

Puts every scenario before the four built-in signers and prints a table.
