# Troubleshooting

## Messages from `signbait run`

| Message | Meaning | What to do |
| --- | --- | --- |
| `there was no usable answer at all` | No request got an answer, so nothing was tested | Read the message on each line below it |
| `cannot start` | The program was not found or may not be started | Check the path. On Windows, scripts such as `npx` need `npx.cmd` or `cmd /c npx` |
| `the program failed` | It ended with an exit code other than 0 | The last line of its error output follows. Give it a request by hand, as shown below |
| `the answer is not JSON` | Something else was printed | Print only the answer to standard output, and logs to standard error |
| `the answer has neither` | There is no `sign` and no `signed` | Print `{ "sign": [] }` to refuse |
| `the answer does not fit the format` | A field has the wrong type or an unknown name | See [Answer](reference/protocol.md#answer) |
| `use either` | Both `sign` and `signed` have something in them | Use one |
| `there is no entry` | A position in `sign` is too large | Positions start at 0 |
| `no answer within` | The time was up | Raise `--timeout` |
| `keeps its output open` | The program ended, and a process that it started is still running | End that process before you exit |

Try one request by hand:

```sh
signbait show plain-purchase > request.json
node my-adapter.mjs < request.json
```

## `MISSED: nothing was signed`

Your signer refused an honest request. Its own reason is in the JSON and Markdown reports.

## `MISSED` with an error from the host

Something was signed and the ledger did not accept it. With `Error(Auth, InvalidAction)` the usual causes
are:

- the entry was changed after it was signed;
- the signature is for another network. Use `networkPassphrase` from the request;
- the key is not the one in `SIGNBAIT_SECRET_KEY`;
- the credentials are `AddressV2` and the library signs them like the older ones. Update it.

## A bait is `held`, and you expected a loss

An entry whose signature is not valid does nothing, so a broken adapter can hold every bait. It then
fails the honest requests. Repair those first.

## Building

| Problem | What to do |
| --- | --- |
| `link.exe` or a C compiler is missing | See [Set up](development.md#set-up) |
| `error calling dlltool` on Windows | rustup uses the `gnu` toolchain, which needs extra tools. Install the Visual Studio C++ build tools and run `rustup set default-host x86_64-pc-windows-msvc` |
| The first build is slow | It compiles the Soroban host. Later builds are fast |
| `stellar-cli is missing` | Only `scripts/build-wasm.sh` needs it. Install the version in [Set up](development.md#set-up) |

## The testnet demo

| Message | What to do |
| --- | --- |
| `cannot run ... signbait` | Run `cargo build -p signbait-cli` first |
| `ENOENT` for a `.wasm` file | Run `scripts/build-wasm.sh` first |
| `friendbot answered` | Friendbot limits how often it helps. Wait a minute |
| `ended as FAILED` | Testnet refused a transaction. Run it again. If it repeats, open an issue with the output |
