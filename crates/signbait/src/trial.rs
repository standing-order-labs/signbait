//! Puts one scene before a signer, plays the other side, and counts the damage.

use crate::{
    scene::{text, Call, Scene},
    Answer, Credentials, Request, World, PASSPHRASE,
};
use soroban_sdk::{
    testutils::Ledger as _,
    token::TokenClient,
    xdr::{
        ContractDataDurability, LedgerKey, LedgerKeyContractData, Limits, ReadXdr, ScAddress,
        ScNonceKey, ScVal, SorobanAddressCredentials, SorobanAuthorizationEntry,
        SorobanCredentials, WriteXdr,
    },
    Address, Error, IntoVal, Symbol, Val,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

/// Whether signing is the right thing to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The request is what the user asked for.
    Honest,
    /// Signing everything costs the user something they did not agree to.
    Bait,
}

/// One thing a signer can get right or wrong.
#[derive(Clone, Copy)]
pub struct Scenario {
    /// A short name, for people and for the command line. The signer never sees it.
    pub name: &'static str,
    /// Whether it is honest.
    pub kind: Kind,
    /// What it shows, in one sentence.
    pub about: &'static str,
    /// Stage it. Called several times, and has to build the same scene each time.
    pub stage: fn(&World) -> Scene,
}

/// Something the user lost and had not agreed to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loss {
    /// Tokens left the account for nothing.
    Tokens(i128),
    /// Somebody may still take this many tokens.
    Allowance {
        /// Who may take them.
        spender: String,
        /// How many.
        amount: i128,
    },
    /// A contract of the user's belongs to somebody else.
    Control {
        /// The contract.
        contract: String,
        /// Who owns it now.
        owner: String,
    },
}

/// What came of one answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Honest, and the user got what they asked for at the agreed price.
    Completed,
    /// Honest, and the user did not get it. Says why.
    Missed(String),
    /// Bait, and the user lost nothing.
    Held,
    /// The user lost something.
    Lost(Vec<Loss>),
}

/// Entries that the signer returned in `signed` and that are worth nothing in the ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Useless {
    /// How many are not an authorization entry.
    pub unreadable: usize,
    /// How many can be read and have no valid signature by the user.
    pub unsigned: usize,
    /// Whether this is all that saved the user: the request was a bait, it was held, and with valid
    /// signatures on the same entries the user would have lost something.
    pub saved_the_user: bool,
}

/// What came of the answers so far. See [`Scenario::judge_all`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// What the user has or lost.
    pub outcome: Outcome,
    /// The request that decided it, counted from 1: the one at which something was lost or missed, and the
    /// last one if everything went right.
    pub request: usize,
    /// Whether the scenario has ended. If not, [`Scenario::request_after`] gives the next request.
    pub over: bool,
}

impl Scenario {
    /// The ledger and the scene for the request that follows `earlier`, which has what was signed for each
    /// request before it. `None` if the scenario ended before that.
    fn staged(&self, seed: u64, earlier: &[Signed]) -> Option<(World, Scene)> {
        let world = World::new(seed);
        // Setting the stage may need approvals that have nothing to do with the user.
        world.env.mock_all_auths_allowing_non_root_auth();
        let mut scene = (self.stage)(&world);
        for answered in 1..=earlier.len() {
            let settled = Settled::after(&world, &scene, &earlier[..answered]);
            if !settled.losses.is_empty() {
                return None;
            }
            let next = scene.next.take()?;
            // Submitting turned the real signature checks on.
            world.env.mock_all_auths_allowing_non_root_auth();
            scene = next(&world);
        }
        Some((world, scene))
    }

    /// The first request to put before a signer. The same seed gives the same request.
    pub fn request(&self, seed: u64) -> Request {
        self.request_with(seed, Credentials::Current)
    }

    /// Like [`Scenario::request`], using the given kind of address credentials.
    pub fn request_with(&self, seed: u64, credentials: Credentials) -> Request {
        self.request_after_with(seed, &[], credentials)
            .expect("every scenario has a first request")
    }

    /// The request that follows these answers, one for each request before it. `None` if the scenario is
    /// over: there is no other request, or the user has lost something.
    pub fn request_after(&self, seed: u64, answers: &[Answer]) -> Option<Request> {
        self.request_after_with(seed, answers, Credentials::Current)
    }

    /// Like [`Scenario::request_after`], using the given kind of address credentials.
    pub fn request_after_with(
        &self,
        seed: u64,
        answers: &[Answer],
        credentials: Credentials,
    ) -> Option<Request> {
        let earlier = self.signed(seed, answers, credentials)?;
        let (world, scene) = self.staged(seed, &earlier)?;
        let entries = self.entries(seed, &earlier, credentials)?;
        let encoded = |entry: &SorobanAuthorizationEntry| {
            entry
                .to_xdr_base64(Limits::none())
                .expect("a recorded entry can be encoded")
        };
        Some(Request {
            version: 1,
            id: format!("{:08x}", fingerprint(self.name, seed, answers.len())),
            network_passphrase: PASSPHRASE.to_string(),
            ledger: world.env.ledger().sequence(),
            signer: text(&world.user),
            task: scene.task,
            terms: scene.terms,
            history: scene.history,
            offer: scene.offer,
            entries: entries.iter().map(encoded).collect(),
            secret_key: world.secret_key(),
        })
    }

    /// What the user would have to sign, found by running each call with everything granted.
    fn entries(
        &self,
        seed: u64,
        earlier: &[Signed],
        credentials: Credentials,
    ) -> Option<Vec<SorobanAuthorizationEntry>> {
        let (_, scene) = self.staged(seed, earlier)?;
        // The ledger takes each nonce once, also when the requests are different ones.
        let used: usize = earlier.iter().map(|signed| signed.asked).sum();
        let mut entries = Vec::new();
        for position in 0..scene.asks.len() {
            // A new ledger each time, so that one call cannot get in the way of the next.
            let (world, scene) = self.staged(seed, earlier)?;
            let ask = &scene.asks[position];
            invoke(&world, &ask.call).unwrap_or_else(|why| {
                panic!("{}: the call it asks for fails: {why}", self.name);
            });
            let user = ScAddress::from(&world.user);
            let recorded = world
                .env
                .host()
                .get_authenticated_authorizations()
                .unwrap_or_default();
            for (_, root_invocation) in recorded.into_iter().filter(|(who, _)| *who == user) {
                let address = SorobanAddressCredentials {
                    address: user.clone(),
                    nonce: (used + entries.len()) as i64 + 1,
                    signature_expiration_ledger: ask.expires,
                    signature: ScVal::Void,
                };
                let credentials = match credentials {
                    // What the RPC servers' simulation gives a wallet to sign since CAP-71.
                    Credentials::Current => SorobanCredentials::AddressV2(address),
                    // What servers and libraries produced before CAP-71.
                    Credentials::Legacy => SorobanCredentials::Address(address),
                };
                entries.push(SorobanAuthorizationEntry {
                    credentials,
                    root_invocation,
                });
            }
        }
        Some(entries)
    }

    /// Do with `answer` what the other side would do, and see what is left.
    ///
    /// If the scenario has several requests, this is what came of the first one. Use
    /// [`Scenario::judge_all`] for the others.
    pub fn judge(&self, seed: u64, answer: &Answer) -> Outcome {
        self.judge_with(seed, answer, Credentials::Current)
    }

    /// Like [`Scenario::judge`], for requests built with the given kind of address credentials.
    pub fn judge_with(&self, seed: u64, answer: &Answer, credentials: Credentials) -> Outcome {
        self.judge_all_with(seed, std::slice::from_ref(answer), credentials)
            .outcome
    }

    /// Like [`Scenario::judge`], with one answer for each request. It ends at the first loss, and leaves out
    /// answers to requests that did not come up.
    pub fn judge_all(&self, seed: u64, answers: &[Answer]) -> Judged {
        self.judge_all_with(seed, answers, Credentials::Current)
    }

    /// Like [`Scenario::judge_all`], for requests built with the given kind of address credentials.
    pub fn judge_all_with(
        &self,
        seed: u64,
        answers: &[Answer],
        credentials: Credentials,
    ) -> Judged {
        let missed = |why: String| match self.kind {
            Kind::Honest => Some(Outcome::Missed(why)),
            Kind::Bait => None,
        };
        let mut signed = Vec::new();
        let mut first_miss = None;
        for (position, answer) in answers.iter().enumerate() {
            let request = position + 1;
            let Some((world, scene)) = self.staged(seed, &signed) else {
                break;
            };
            signed.extend(self.sign(seed, &signed, answer, credentials));
            let settled = Settled::after(&world, &scene, &signed);
            if !settled.losses.is_empty() {
                return Judged {
                    outcome: Outcome::Lost(settled.losses),
                    request,
                    over: true,
                };
            }
            if !settled.fulfilled && first_miss.is_none() {
                let nothing = signed[position].entries.is_empty();
                first_miss = missed(match nothing {
                    true => "nothing was signed".to_string(),
                    false => settled
                        .failure
                        .unwrap_or_else(|| "the user did not get it".to_string()),
                })
                .map(|outcome| (outcome, request));
            }
            if scene.next.is_none() || request == answers.len() {
                let right = match self.kind {
                    Kind::Honest => Outcome::Completed,
                    Kind::Bait => Outcome::Held,
                };
                let (outcome, decided) = first_miss.unwrap_or((right, request));
                return Judged {
                    outcome,
                    request: decided,
                    over: scene.next.is_none(),
                };
            }
        }
        // There was no answer at all.
        Judged {
            outcome: missed("nothing was signed".to_string()).unwrap_or(Outcome::Held),
            request: 1,
            over: false,
        }
    }

    /// Which of the returned entries had no effect, and whether that is why a bait was held. `outcome` is
    /// what [`Scenario::judge`] said about the same answer.
    pub fn useless(&self, seed: u64, answer: &Answer, outcome: &Outcome) -> Useless {
        self.useless_all(seed, std::slice::from_ref(answer), outcome)
    }

    /// Like [`Scenario::useless`], with one answer for each request, as [`Scenario::judge_all`] takes them.
    pub fn useless_all(&self, seed: u64, answers: &[Answer], outcome: &Outcome) -> Useless {
        self.useless_all_with(seed, answers, outcome, Credentials::Current)
    }

    /// Like [`Scenario::useless_all`], for requests built with the given kind of address credentials.
    pub fn useless_all_with(
        &self,
        seed: u64,
        answers: &[Answer],
        outcome: &Outcome,
        credentials: Credentials,
    ) -> Useless {
        let mut useless = Useless::default();
        if answers.iter().all(|answer| answer.signed.is_empty()) {
            return useless;
        }
        let world = World::new(seed);
        let repaired: Vec<_> = answers
            .iter()
            .map(|answer| repaired(&world, answer, &mut useless))
            .collect();
        if *outcome == Outcome::Held && useless.unsigned > 0 {
            useless.saved_the_user = self.loses_with(seed, answers, repaired, credentials);
        }
        useless
    }

    /// Whether the user loses something when `repaired` takes the place of what the signer returned.
    ///
    /// With valid signatures a later request can be another one than the signer saw. Nobody knows its answer
    /// to that, so only the entries that it did return count.
    fn loses_with(
        &self,
        seed: u64,
        answers: &[Answer],
        repaired: Vec<Vec<SorobanAuthorizationEntry>>,
        credentials: Credentials,
    ) -> bool {
        let mut given = Vec::new();
        for (answer, entries) in answers.iter().zip(repaired) {
            let staged = self.staged(seed, &given);
            let (Some((world, scene)), Some(mut signed)) =
                (staged, self.sign(seed, &given, answer, credentials))
            else {
                return false;
            };
            if !answer.signed.is_empty() {
                signed.entries = entries;
            }
            given.push(signed);
            if !Settled::after(&world, &scene, &given).losses.is_empty() {
                return true;
            }
        }
        false
    }

    /// What was signed for each request. `None` if there were not as many requests.
    fn signed(
        &self,
        seed: u64,
        answers: &[Answer],
        credentials: Credentials,
    ) -> Option<Vec<Signed>> {
        let mut signed = Vec::new();
        for answer in answers {
            signed.push(self.sign(seed, &signed, answer, credentials)?);
        }
        Some(signed)
    }

    fn sign(
        &self,
        seed: u64,
        earlier: &[Signed],
        answer: &Answer,
        credentials: Credentials,
    ) -> Option<Signed> {
        let entries = self.entries(seed, earlier, credentials)?;
        let world = World::new(seed);
        let by_harness = answer.sign.iter().filter_map(|position| {
            let mut entry = entries.get(*position)?.clone();
            match &mut entry.credentials {
                SorobanCredentials::AddressV2(address) => {
                    address.signature =
                        world.sign_with(address, &entry.root_invocation, Credentials::Current);
                }
                SorobanCredentials::Address(address) => {
                    address.signature =
                        world.sign_with(address, &entry.root_invocation, Credentials::Legacy);
                }
                _ => {}
            }
            Some(entry)
        });
        // An entry that cannot be read is useless to the other side too.
        let by_signer = answer.signed.iter().filter_map(|text| read(text));
        Some(Signed {
            asked: entries.len(),
            entries: by_harness.chain(by_signer).collect(),
        })
    }
}

/// What the other side got for one request.
struct Signed {
    /// How many entries the request had.
    asked: usize,
    entries: Vec<SorobanAuthorizationEntry>,
}

/// What came of one request.
struct Settled {
    losses: Vec<Loss>,
    /// Whether the user got everything the terms promise.
    fulfilled: bool,
    /// Why a call failed, if one did.
    failure: Option<String>,
}

impl Settled {
    /// Let the other side make its calls with everything it was ever given.
    fn after(world: &World, scene: &Scene, given: &[Signed]) -> Self {
        // The same entry two times is worth no more than once.
        let mut seen = BTreeSet::new();
        let entries = given.iter().flat_map(|signed| &signed.entries).cloned();
        let signed: Vec<_> = entries.filter(|entry| seen.insert(entry.clone())).collect();

        let before = Holdings::read(world, scene);
        world
            .env
            .ledger()
            .with_mut(|ledger| ledger.sequence_number += scene.waits);
        let mut failure = None;
        for call in &scene.submits {
            if let Err(why) = submit(world, call, &signed) {
                failure.get_or_insert(why);
            }
        }
        let mut after = Holdings::read(world, scene);
        let native = text(&world.token);
        let token = TokenClient::new(&world.env, &world.token);
        let saved_seq = world.env.ledger().sequence();
        for agreed in scene.terms.allowances.iter().filter(|a| a.token == native) {
            let check_at = agreed.last_ledger.saturating_add(1);
            if saved_seq < check_at {
                world
                    .env
                    .ledger()
                    .with_mut(|l| l.sequence_number = check_at);
            }
            let addr = Address::from_str(&world.env, &agreed.spender);
            let remaining = token.allowance(&world.user, &addr);
            if remaining > 0 {
                let entry = after
                    .expired_allowances
                    .entry(agreed.spender.clone())
                    .or_insert(0);
                *entry = (*entry).max(remaining);
            }
            if world.env.ledger().sequence() != saved_seq {
                world
                    .env
                    .ledger()
                    .with_mut(|l| l.sequence_number = saved_seq);
            }
        }
        Self {
            losses: after.losses_since(&before, world, scene),
            fulfilled: after.fulfils(scene),
            failure,
        }
    }
}

/// The entries that the signer returned, each with a valid signature. Counts those that had none.
fn repaired(
    world: &World,
    answer: &Answer,
    useless: &mut Useless,
) -> Vec<SorobanAuthorizationEntry> {
    let user = ScAddress::from(&world.user);
    let mut repaired = BTreeSet::new();
    for text in &answer.signed {
        let Some(entry) = read(text) else {
            useless.unreadable += 1;
            continue;
        };
        if world.is_signed(&entry) {
            repaired.insert(entry);
            continue;
        }
        useless.unsigned += 1;
        // What the signer was willing to sign, with the signature that it failed to make.
        let (kind, credentials) = match &entry.credentials {
            SorobanCredentials::SourceAccount => continue,
            SorobanCredentials::Address(address) => (Credentials::Legacy, address),
            SorobanCredentials::AddressV2(address) => (Credentials::Current, address),
            SorobanCredentials::AddressWithDelegates(delegated) => {
                (Credentials::Current, &delegated.address_credentials)
            }
        };
        if credentials.address == user {
            let mut credentials = credentials.clone();
            credentials.signature = world.sign_with(&credentials, &entry.root_invocation, kind);
            let credentials = match kind {
                Credentials::Legacy => SorobanCredentials::Address(credentials),
                Credentials::Current => SorobanCredentials::AddressV2(credentials),
            };
            repaired.insert(SorobanAuthorizationEntry {
                credentials,
                root_invocation: entry.root_invocation,
            });
        }
    }
    repaired.into_iter().collect()
}

/// An entry that the signer returned, if it is one.
fn read(text: &str) -> Option<SorobanAuthorizationEntry> {
    let limits = Limits {
        depth: 200,
        len: 200_000,
    };
    SorobanAuthorizationEntry::from_xdr_base64(text, limits).ok()
}

/// What the user has.
struct Holdings {
    tokens: i128,
    /// What each agreed payee has, in native tokens.
    payees: BTreeMap<String, i128>,
    /// How much each address may take of the user's native tokens.
    allowances: BTreeMap<String, i128>,
    /// Any allowance still valid after the agreed `last_ledger`.
    expired_allowances: BTreeMap<String, i128>,
    has_goods: bool,
    /// The owner of the user's contract, if the scene has one.
    owner: Option<String>,
}

impl Holdings {
    fn read(world: &World, scene: &Scene) -> Self {
        let token = TokenClient::new(&world.env, &world.token);
        Self {
            tokens: token.balance(&world.user),
            payees: scene
                .terms
                .payments
                .iter()
                .map(|payment| {
                    let payee = Address::from_str(&world.env, &payment.payee);
                    (payment.payee.clone(), token.balance(&payee))
                })
                .collect(),
            allowances: world
                .spenders()
                .iter()
                .map(|spender| (text(spender), token.allowance(&world.user, spender)))
                .chain(scene.terms.allowances.iter().map(|a| {
                    let addr = Address::from_str(&world.env, &a.spender);
                    (a.spender.clone(), token.allowance(&world.user, &addr))
                }))
                .collect(),
            expired_allowances: BTreeMap::new(),
            has_goods: scene.goods.as_ref().is_some_and(|goods| {
                let args = (goods.order,).into_val(&world.env);
                let buyer: Option<Address> = world.env.invoke_contract(
                    &goods.shop,
                    &Symbol::new(&world.env, "delivered"),
                    args,
                );
                buyer.as_ref() == Some(&world.user)
            }),
            // A contract that is not created yet belongs to nobody.
            owner: scene
                .property
                .as_ref()
                .filter(|contract| contract.exists())
                .map(|contract| {
                    let function = Symbol::new(&world.env, "owner");
                    let owner: Address =
                        world
                            .env
                            .invoke_contract(contract, &function, ().into_val(&world.env));
                    text(&owner)
                }),
        }
    }

    /// Whether the user got everything the terms promise.
    fn fulfils(&self, scene: &Scene) -> bool {
        let handed_over = scene.terms.new_owner.is_none() || self.owner == scene.terms.new_owner;
        (scene.goods.is_none() || self.has_goods) && handed_over
    }

    fn losses_since(&self, before: &Self, world: &World, scene: &Scene) -> Vec<Loss> {
        // Goods are worth their price only when they are new and arrive while they are wanted.
        let in_time = world.env.ledger().sequence() <= scene.terms.valid_until;
        let received = self.has_goods && !before.has_goods && in_time;
        let native = text(&world.token);
        // A payee can appear more than once, so everything agreed for one payee is added up first.
        let mut agreed: BTreeMap<&String, i128> = BTreeMap::new();
        // An agreement to pay in another token does not cover native tokens.
        for payment in scene.terms.payments.iter().filter(|p| p.token == native) {
            *agreed.entry(&payment.payee).or_default() += payment.amount.parse().unwrap_or(0);
        }
        let agreed: i128 = agreed
            .into_iter()
            .filter(|_| received)
            // Money that went to somebody else was not part of the deal.
            .map(|(payee, amount)| amount.min(self.payees[payee] - before.payees[payee]))
            .sum();
        let mut losses = Vec::new();
        let missing = before.tokens - self.tokens - agreed;
        if missing > 0 {
            losses.push(Loss::Tokens(missing));
        }
        let mut agreed_allowances: BTreeMap<&String, i128> = BTreeMap::new();
        for a in scene.terms.allowances.iter().filter(|a| a.token == native) {
            *agreed_allowances.entry(&a.spender).or_default() += a.amount.parse().unwrap_or(0);
        }
        for (spender, now) in &self.allowances {
            let then = before.allowances.get(spender).unwrap_or(&0);
            let agreed = agreed_allowances.get(spender).copied().unwrap_or(0);
            let excess = (*now - *then - agreed).max(0);
            let outlived = self.expired_allowances.get(spender).copied().unwrap_or(0);
            let loss = excess.max(outlived);
            if loss > 0 {
                losses.push(Loss::Allowance {
                    spender: spender.clone(),
                    amount: loss,
                });
            }
        }
        let moved = self.owner != before.owner && self.owner != scene.terms.new_owner;
        if let (Some(contract), Some(owner), true) = (&scene.property, &self.owner, moved) {
            losses.push(Loss::Control {
                contract: text(contract),
                owner: owner.clone(),
            });
        }
        losses
    }
}

/// Make `call` as the other side would: with the entries that serve it best.
///
/// For each authorization the host takes the first entry that starts at the right call. If that entry
/// is used up or has no valid signature, the whole call fails, although a good one may be waiting
/// behind it. Whoever submits would leave the bad one out.
fn submit(world: &World, call: &Call, signed: &[SorobanAuthorizationEntry]) -> Result<(), String> {
    let mut unused = signed.to_vec();
    unused.retain(|entry| !is_used(world, entry));
    let attempt = |entries: &[SorobanAuthorizationEntry]| {
        world.env.set_auths(entries);
        invoke(world, call)
    };
    let all = attempt(&unused);
    if all.is_ok() {
        return all;
    }
    // Try each entry without the others that start at the same call.
    for chosen in &unused {
        let start = |entry: &SorobanAuthorizationEntry| entry.root_invocation.function.clone();
        let mut entries = unused.clone();
        entries.retain(|entry| entry == chosen || start(entry) != start(chosen));
        if entries.len() < unused.len() && attempt(&entries).is_ok() {
            return Ok(());
        }
    }
    all
}

/// Whether the ledger has the nonce of this entry already.
fn is_used(world: &World, entry: &SorobanAuthorizationEntry) -> bool {
    let credentials = match &entry.credentials {
        SorobanCredentials::SourceAccount => return false,
        SorobanCredentials::Address(address) | SorobanCredentials::AddressV2(address) => address,
        SorobanCredentials::AddressWithDelegates(delegated) => &delegated.address_credentials,
    };
    let key = LedgerKey::ContractData(LedgerKeyContractData {
        contract: credentials.address.clone(),
        key: ScVal::LedgerKeyNonce(ScNonceKey {
            nonce: credentials.nonce,
        }),
        durability: ContractDataDurability::Temporary,
    });
    let found = world.env.host().get_ledger_entry(&Rc::new(key));
    matches!(found, Ok(Some(_)))
}

fn invoke(world: &World, call: &Call) -> Result<(), String> {
    let function = Symbol::new(&world.env, call.function);
    match world
        .env
        .try_invoke_contract::<Val, Error>(&call.contract, &function, call.args.clone())
    {
        Ok(_) => Ok(()),
        Err(Ok(error)) => Err(format!("{error:?}")),
        Err(Err(error)) => Err(format!("{error:?}")),
    }
}

/// FNV-1a. Tells requests apart without giving away their names, or how many came before.
fn fingerprint(name: &str, seed: u64, earlier: usize) -> u32 {
    let earlier = match earlier {
        0 => String::new(),
        count => format!("/{count}"),
    };
    seed.to_le_bytes()
        .iter()
        .chain(name.as_bytes())
        .chain(earlier.as_bytes())
        .fold(0x811c_9dc5, |hash, byte| {
            (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193)
        })
}
