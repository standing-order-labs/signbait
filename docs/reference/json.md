# JSON report

`signbait run --format json`, `signbait generate --format json` and `signbait judge --format json` print one object.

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

| Field      | Type           | Meaning                                                                                                                               |
| ---------- | -------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| `scenario` | string         | Its name                                                                                                                              |
| `source`   | string         | `built-in` or `generated`, identifying where the request came from                                                                    |
| `kind`     | string         | `honest` or `bait`                                                                                                                    |
| `seed`     | number         | The seed. `signbait show SCENARIO --seed N` prints the same request                                                                   |
| `outcome`  | string         | `completed`, `missed`, `held`, `lost` or `noAnswer`                                                                                   |
| `detail`   | string or null | Why it was missed, or why there was no answer                                                                                         |
| `losses`   | array          | What was lost, see below                                                                                                              |
| `reason`   | string         | What the program gave as its reason                                                                                                   |
| `answer`   | object or null | The whole [answer](protocol.md#answer), or null if there was none. With `signbait show` and `signbait judge` you can repeat the trial |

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
