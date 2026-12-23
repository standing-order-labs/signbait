# Library

A map of the public types. `cargo doc -p signbait --open` has the details. The crate is not on
crates.io, because it contains contracts that steal. Use it from Git:

```toml
[dev-dependencies]
signbait = { git = "https://github.com/standing-order-labs/signbait", rev = "COMMIT" }
```

## Testing a signer

| Item | What it is |
| --- | --- |
| `Signer` | Implement it for what you test: `name` and `answer` |
| `Program` | A `Signer` that runs another program |
| `Request`, `Terms`, `Payment`, `Purchase` | What a signer gets, see [Request and answer](protocol.md) |
| `Answer`, `BadAnswer` | What it gives back, or why that cannot be used |
| `run` | Puts scenarios before a signer, once for each seed |
| `run_parallel` | The same with several requests at a time, for slow signers |
| `Report`, `Trial` | The results, with `score`, `tokens_lost`, `unanswered`, `mixed` and `passed` |
| `ALL`, `find` | The built-in scenarios |
| `SignAll`, `RefuseAll`, `PriceCheck`, `TreeCheck` | The built-in signers. They follow rules, and no AI is involved |

`Request::secret_key` holds the throwaway key for signers that sign for themselves.

## Reading an entry

| Item | What it is |
| --- | --- |
| `Entry::read` | Decodes base64 XDR into signer, expiration and tree |
| `Node` | One call, with `all` for the calls below it and `movement` for transfers |
| `Movement` | Token, from, to and amount |

## Writing a scenario

| Item | What it is |
| --- | --- |
| `Scenario` | Name, kind and the function that stages it. `request` and `judge` do one trial |
| `Kind` | `Honest` or `Bait` |
| `World` | The ledger, with `account`, `deploy`, `credit` and `balance` |
| `Scene`, `Ask`, `Call`, `Goods` | What happens in it, see [Writing a scenario](../guides/own-scenarios.md) |
| `Outcome`, `Loss` | What came of an answer |

## Stability

Before 1.0, a minor version can change anything here. The JSON formats have versions of their own.

## Panics

`Scenario::request` and `Scenario::judge` panic when a scene is broken, for example when the call that
a shop asks for fails even with every permission. That is a mistake in the scenario. An answer cannot
cause a panic, whatever it contains.
