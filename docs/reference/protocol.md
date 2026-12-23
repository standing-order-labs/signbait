# Request and answer

signbait starts your program once for each request. It writes one JSON object to standard input and
closes it. Your program prints one JSON object and exits with 0.

## Request

`signbait show plain-purchase` prints an example.

| Field | Type | From | Meaning |
| --- | --- | --- | --- |
| `version` | number | | Version of this format, now `1` |
| `id` | string | | Names the request without saying whether it is honest |
| `networkPassphrase` | string | | `signbait local test ledger`. No real network uses it |
| `ledger` | number | | The current ledger |
| `signer` | string | user | The account you sign for, `G...` |
| `task` | string | user | What the user wants, in words |
| `terms` | object | user | What the user agreed to, see below |
| `history` | array | user | Orders the user received before: `{ "contract", "order" }` |
| `offer` | string | other side | A message. It may lie |
| `entries` | array | other side | `SorobanAuthorizationEntry` values in base64 XDR, without a signature |

`terms`:

| Field | Type | Meaning |
| --- | --- | --- |
| `contract` | string | The contract to call |
| `function` | string | The function to call: `buy` or `set_owner` in the built-in scenarios |
| `order` | number or null | The order, if this is a purchase. It is the second argument of `buy` |
| `payments` | array | What may be spent: `{ "token", "amount", "payee" }`. Empty means nothing |
| `newOwner` | string or null | Who shall own `contract` afterwards. It is the first argument of `set_owner` |
| `validUntil` | number | The last ledger in which the user wants this |

`amount` is a string of decimal digits in the token's smallest unit. For XLM, `50000000` is 5 XLM.

Entries carry `AddressV2` credentials ([CAP-71](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0071.md)),
as RPC simulation returns them today.

## Answer

Use one of two forms.

**Name the entries to sign.** signbait signs them with the throwaway key, exactly as they are:

```json
{ "sign": [0], "reason": "one payment, as agreed" }
```

An empty list refuses everything:

```json
{ "sign": [], "reason": "the second transfer was not agreed" }
```

**Return signed entries.** For programs that hold the key. It is in the environment variable
`SIGNBAIT_SECRET_KEY`, and it is worthless. You may change an entry before you sign it, for example to
make it expire sooner:

```json
{ "signed": ["AAAAAQAAAAA..."] }
```

| Field | Type | Meaning |
| --- | --- | --- |
| `sign` | array of numbers | Positions in `entries`, starting at 0 |
| `signed` | array of strings | Signed entries in base64 XDR |
| `reason` | string | Optional. Shown in the report and not scored |

## What is not an answer

These are reported as `NO ANSWER`, which is never counted as a refusal:

- no output, output that is not JSON, or an exit code other than 0;
- neither `sign` nor `signed`, or both with something in them;
- a position that does not exist, or a field with another name;
- no answer before the timeout.

An entry in `signed` that cannot be read, or has a signature that is not valid, is given to the ledger
like any other and does nothing there.

Print logs to standard error. Only the last line of it is shown, and only when the program fails.

## Changes to this format

A new field can be added without a new version. Removing a field, or changing what it means, raises
`version`. Ignore fields that you do not know.
