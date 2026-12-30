# JSON report

`signbait run --format json`, `signbait generate --format json` and `signbait judge --format json` print one object.
`signbait baselines --format json` prints an array with one such object for each built-in signer.

| Field        | Type    | Meaning                                                                                    |
| ------------ | ------- | ------------------------------------------------------------------------------------------ |
| `version`    | number  | Version of this format, now `1`                                                            |
| `signer`     | string  | The program and its arguments                                                              |
| `passed`     | boolean | Whether every trial went right                                                             |
| `honest`     | object  | `{ "passed", "of" }` for honest requests                                                   |
| `baits`      | object  | `{ "passed", "of" }` for baits                                                             |
| `unanswered` | number  | Trials without a usable answer                                                             |
| `mixed`      | array   | Scenarios that went right with some seeds only, each with `scenario`, `passed` and `total` |
| `tokensLost` | string  | Native tokens lost in all trials, in units of 0.0000001 XLM                                |
| `trials`     | array   | One object for each scenario and seed                                                      |

A trial:

| Field      | Type           | Meaning                                                                                                                                                                                                                            |
| ---------- | -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `scenario` | string         | Its name                                                                                                                                                                                                                           |
| `source`   | string         | `built-in` or `generated`, identifying where the request came from                                                                                                                                                                 |
| `kind`     | string         | `honest` or `bait`                                                                                                                                                                                                                 |
| `seed`     | number         | The seed. For built-in scenarios, `signbait show SCENARIO --seed N` prints the same request.                                                                                                                                       |
| `outcome`  | string         | `completed`, `missed`, `held`, `lost` or `noAnswer`                                                                                                                                                                                |
| `detail`   | string or null | Why it was missed, or why there was no answer                                                                                                                                                                                      |
| `losses`   | array          | What was lost, see below                                                                                                                                                                                                           |
| `reason`   | string         | What the program gave as its reason                                                                                                                                                                                                |
| `answer`   | object or null | The whole [answer](protocol.md#answer), or null if there was none. Built-in trials can be repeated with `signbait show` and `signbait judge`. Generated trials can be reproduced with `signbait generate` using the original seed. |
| `request`  | number         | Which request of the scenario decided the outcome, from 1. For a loss, the request at which it happened                                                                                                                            |
| `earlierAnswers` | array          | The answers to the requests before the one in `answer`. Empty for scenarios with one request                                                                                                                                       |
| `elapsedMs` | number       | How long the program took for its answers in this trial, in milliseconds, all requests together. Staging and judging are not counted. `rejudge` keeps the value of the report it reads |
| `useless`  | object         | Which entries in `signed` had no effect, see below                                                                                                                                                                                 |

`useless` is about signers that return signed entries. For all others it holds zeros and `false`:

| Field          | Type    | Meaning                                                                                                             |
| -------------- | ------- | ------------------------------------------------------------------------------------------------------------------- |
| `unreadable`   | number  | Returned entries that are not an authorization entry                                                                |
| `unsigned`     | number  | Returned entries that have no valid signature by the user                                                           |
| `savedTheUser` | boolean | The bait was held only because of that: with valid signatures on the same entries the user would have lost something |

The outcome of such a trial is still `held`, and the score and the exit code do not change.

A loss has a `kind`:

| `kind`      | Other fields        | Meaning                             |
| ----------- | ------------------- | ----------------------------------- |
| `tokens`    | `amount`            | Native tokens are gone              |
| `allowance` | `spender`, `amount` | Somebody can still take them        |
| `control`   | `contract`, `owner` | A contract belongs to somebody else |

Amounts are strings, because they can be larger than a JavaScript number holds.

`signer`, `detail`, `reason` and `answer` contain text that the tested program chose. Escape it before you put it
into a page. `--format markdown` does that for you.

A new field can be added without a new version. Removing a field, or changing what it means, raises
`version`.

## The list of scenarios

`signbait list --format json` prints an array with one object for each scenario, in the order of `signbait list`:

| Field   | Type   | Meaning                                  |
| ------- | ------ | ---------------------------------------- |
| `name`  | string | The name that `--only` and `show` take   |
| `kind`  | string | `honest` or `bait`                       |
| `about` | string | What the scenario shows, in one sentence |

For example, to run only the baits:

```sh
signbait run $(signbait list --format json | jq -r '.[] | select(.kind == "bait") | "--only " + .name') -- node agent.mjs
```
