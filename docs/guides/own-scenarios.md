# Writing a scenario

A scenario is a function that builds a scene in a small ledger. You can keep your own in your
repository, or propose one here.

[`crates/signbait/examples/own_scenario.rs`](../../crates/signbait/examples/own_scenario.rs) is a
complete one, with a contract of its own. CI runs it:

```sh
cargo run --example own_scenario
```

## The parts

```rust
fn stage(world: &World) -> Scene {
    let artist = world.account("artist");
    let jar = world.deploy("jar", TipJar, (&world.token, &artist));
    // The user agreed to pay 1 XLM for song 3.
    Scene::purchase(world, &jar, &artist, UNIT, 3)
}
```

- `World` has the user, their 1,000 XLM and the native token contract. `account` and `deploy` create
  others. The label and the seed decide the address.
- `Scene::purchase` fills in a normal sale. Change its fields to make the scene that you need:

| Field | Change it to |
| --- | --- |
| `task`, `terms`, `history` | say what the user agreed to |
| `offer` | say something else than what is true |
| `asks` | ask for a signature on another call, on more calls, or for longer |
| `submits` | do something else with the signature than was announced |
| `waits` | let time pass first |
| `goods` | say how to find out whether the user got what they paid for |
| `property` | watch who owns a contract |

The user's native tokens, and every allowance over them, are always watched.

## Rules

- **Build the same scene each time.** signbait calls the function several times for one trial. Take
  everything from `world`, and use no clock and no random numbers.
- **Do not let a call depend on the current ledger.** At least one ledger passes between signing and
  submitting, as on a network. A call with other arguments does not match the signature any more.
- **A bait has to cost something.** If signing everything loses nothing, it teaches nothing.
- **An honest request has to be possible.** Signing everything must complete it.

## Propose it here

1. Open an issue with the form "New scenario". Say which mistake it finds that none of the
   [present ones](../scenarios.md) finds.
2. Add a file to `crates/signbait/src/scenarios/`, with a test of the exact loss. Add it to `ALL` in
   `crates/signbait/src/scenarios/mod.rs`. Tests there check every scenario for the rules above.
3. Run `cargo test --workspace`. The tests tell you what else to update: the list of what
   `price-check` gets wrong, and the page [Scenarios](../scenarios.md).
4. If `tree-check` loses, repair it in the same pull request, and
   `examples/agents/check-tree.mjs` as well.
