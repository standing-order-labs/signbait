# Contributing

Thank you for looking. This page says how to get a change in.

## Pick something

- Issues that are open and unassigned are free. Comment to claim one, and wait until you are assigned
  before you start, so that two people do not do the same work.
- If you hear nothing within 5 business days, ask again in the issue.
- For something new, open an issue first and describe the problem. A small repair needs no issue.
- An issue that stays quiet for 10 days after it was assigned may go to someone else. Tell us if you
  need longer. That is fine.

## Make the change

1. Fork the repository and create a branch.
2. Set up as [Development](docs/development.md) describes.
3. Write the test first when you repair something. It should fail before your change.
4. Update the page in `docs/` that describes what you changed, and add a line to
   [CHANGELOG.md](CHANGELOG.md) if users will notice.
5. Run the checks listed in [Development](docs/development.md#checks).
6. Open a pull request. If it finishes an issue, its description must include
   `Closes #<issue number>`.

Keep one pull request to one topic. Commit messages start with a type, such as `fix(lib): ...` or
`docs: ...`, and say why in the body when the reason is not obvious.

## What gets accepted

A change is merged when CI is green, a maintainer has understood it, and these hold:

- An answer that is missing or broken is never counted as held.
- A bait shows a mistake that no present scenario shows, and costs a careless signer something.
- An honest scenario can be completed by a careful signer.
- The harness and the command line still cannot use a real key or reach a network.
- New behaviour has a test that fails without it. Tests are not removed or loosened to get to green.
- No result for a named AI model or product is claimed without the date, the version and the raw report.
- Text is in plain words and claims nothing that was not run.

You may use AI tools. You are the author of what you submit: run it, and be ready to explain every
line in review.

## Security

Do not open an issue for a theft that signbait counted as held, or for a real signer that falls for a bait.
See [SECURITY.md](SECURITY.md).

By contributing you agree that your work is licensed under [Apache-2.0](LICENSE) and that you follow
the [code of conduct](CODE_OF_CONDUCT.md).
