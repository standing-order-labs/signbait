# Glossary

| Word | Meaning |
| --- | --- |
| Adapter | A small program between signbait and your signer |
| Allowance | Permission for somebody to take tokens later, given with `approve` |
| Answer | What a signer gives back: positions to sign, or signed entries |
| Authorization entry | What an account signs so that others can make a call for it. Contains a tree of calls |
| Bait | A request that costs the user something if it is signed as it is |
| CAP-71 | The change to Stellar that added credentials which also sign the account's address |
| Credentials | The part of an entry with the account, a nonce, the expiration and the signature |
| Entry | Short for authorization entry |
| Harness | The part of signbait that stages, submits and counts |
| Host | The program that runs contracts on Stellar. signbait uses it as a library |
| Ledger | A block on Stellar, about every five seconds. Also the state that it leaves |
| Offer | What the other side says. Not to be trusted |
| Payee | Who receives a payment |
| Scene | The accounts, contracts and calls of one scenario |
| Seed | A number that decides every address and key of a request |
| Signer | Whatever decides about a signature: a wallet, a service, an agent |
| Stray authorization | An entry that covers an inner call and not the outer one |
| Terms | What the user agreed to, in a form that a program can check |
| Trial | One scenario with one seed and one answer |
| XDR | The binary format of Stellar's data |
