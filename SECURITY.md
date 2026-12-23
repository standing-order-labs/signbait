# Security

## What this repository contains

signbait is a defensive test harness. It contains contracts that steal, and requests that try to trick
a signer. They exist so that the people who build signers can find mistakes before somebody else does.

- **Run them in the local test ledger or on testnet only, with throwaway keys.** The command line has no
  code to reach a network. The demo is fixed to testnet and creates its own accounts.
- **Test your own signer, or one whose owner asked you to.** Do not point these requests at a live
  service or at somebody else's agent.
- **Do not deploy the bait contracts where people could mistake them for real ones.** They are not
  published to crates.io for that reason.

A pull request that makes it easier to use a bait against real people will be turned down.

## Report in private

Use GitHub's [private form](https://github.com/standing-order-labs/signbait/security/advisories/new).
Please do not open a public issue.

Report these:

- signbait says that a signer held a bait, and the user did lose something;
- a tested program can make the harness run something, read files, or report a result that is not true;
- anything that would make the harness use a real key or reach a network.

Say which commit you used and how to repeat it. A failing test is the best report.

You get a first answer within 5 business days. We then agree with you on when to publish. Reporters are
credited in the changelog unless they prefer not to be.

## If a real signer falls for a bait

Do not report it here and do not post it in public. Tell the people who make that signer in private and
give them time to repair it. `signbait show` prints a request that they can use to repeat it.

## Supported versions

Only the latest commit on `main`, until the first release. After that, the latest release.

## Status

The code has not been audited. The [threat model](docs/threat-model.md) lists known risks.
