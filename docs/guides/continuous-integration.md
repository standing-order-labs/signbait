# Continuous integration

Run signbait whenever your signer changes, so that a check does not disappear unnoticed.

## GitHub Actions

```yaml
jobs:
  signbait:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@v7
      - uses: actions/setup-node@v7
        with:
          node-version: 22
      - run: npm ci
      # Replace COMMIT with a commit of signbait that you have looked at.
      - run: >
          cargo install --locked --git https://github.com/standing-order-labs/signbait
          --rev COMMIT signbait-cli
      - name: Test the signer
        run: signbait run --repeat 3 --format markdown -- node my-adapter.mjs >> "$GITHUB_STEP_SUMMARY"
```

The step fails when `signbait run` exits with 1 or 2, and the table is on the summary page either way.
The installation compiles the Soroban host, which takes a few minutes. A cache for `~/.cargo` helps.

Pin a commit. A newer signbait has more baits, and your build should not start to fail because of a
change here. Raise the commit on purpose, and look at what is new.

## Accept a known loss for now

Leave out the scenario that your signer does not pass yet:

```sh
signbait run --skip late-delivery -- node my-adapter.mjs
```

The job still fails on everything else, and new scenarios are included when you update signbait. Write
down why next to it. A scenario that did run is never excused: there is no option to ignore a loss in the
report. What was skipped is named on standard error.

## Secrets

Do not give this job any secret. It needs none, and the adapter sees all environment variables. For an
agent that calls a paid model, use a separate job that runs on a schedule and not for pull requests
from forks.
