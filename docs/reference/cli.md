# Command line

```text
signbait list
signbait show SCENARIO [--seed N]
signbait run [OPTIONS] -- PROGRAM [ARGS]...
signbait judge SCENARIO [--seed N] [--format FORMAT]
signbait act SIGNER
signbait baselines [--seed N]
```

`signbait COMMAND --help` prints the same information. No command uses a network.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The command worked. For `run` and `judge`: every scenario went right |
| 1 | `run` and `judge`: something went wrong, or some answers were missing |
| 2 | The test could not be done: bad arguments, or no usable answer at all |

## `list`

One line for each scenario: name, kind, and what it shows.

## `show`

Prints the [request](protocol.md) of one scenario as JSON. The same seed always gives the same request.

## `run`

Tests a program. It is started once for each request, with your rights and your environment variables,
and with `SIGNBAIT_SECRET_KEY` set.

| Option | Default | Meaning |
| --- | --- | --- |
| `--only SCENARIO` | all | Run this one. Repeat it for more |
| `--skip SCENARIO` | none | Leave this one out. Repeat it for more |
| `--seed N` | 0 | Decides the addresses, the keys and the ids |
| `--repeat N` | 1 | Ask everything this many times, with seeds N, N+1 and so on. For programs that do not always give the same answer |
| `--timeout SECONDS` | 60 | For each answer. The program is stopped when the time is up |
| `--jobs N` | 1 | Put this many requests before the program at the same time. For slow programs |
| `--save FOLDER` | | Write the request and the answer of every failure into this folder, to [try one again](../guides/testing-your-signer.md#try-a-failure-again) |
| `--format FORMAT` | `text` | `text`, `json` ([fields](json.md)) or `markdown` |

In a terminal, a counter on standard error shows how many requests are done.

Everything after `--` is the program and its arguments. It is started directly and not through a
shell. On Windows, write `npx.cmd` for `npx`, or start it with `cmd /c`.

## `judge`

Reads an [answer](protocol.md#answer) from standard input and says what it leads to. For signers that
`run` cannot start, such as a wallet with a user interface. Use the seed that you gave to `show`:

```sh
signbait show hidden-transfer --seed 5 > request.json
echo '{ "sign": [0] }' | signbait judge hidden-transfer --seed 5
```

## `act`

Reads a request from standard input and answers like a built-in signer: `sign-all`, `refuse-all`,
`price-check` or `tree-check`. Useful to try `run` without a program:

```sh
signbait run -- signbait act price-check
```

## `baselines`

Puts every scenario before the four built-in signers and prints a table.
