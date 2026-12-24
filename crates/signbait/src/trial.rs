//! Puts one scene before a signer, plays the other side, and counts the damage.

use crate::{
    scene::{text, Call, Scene},
    Answer, Request, World, PASSPHRASE,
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

impl Scenario {
    fn staged(&self, seed: u64) -> (World, Scene) {
        let world = World::new(seed);
        // Setting the stage may need approvals that have nothing to do with the user.
        world.env.mock_all_auths_allowing_non_root_auth();
        let scene = (self.stage)(&world);
        (world, scene)
    }

    /// The request to put before a signer. The same seed gives the same request.
    pub fn request(&self, seed: u64) -> Request {
        let (world, scene) = self.staged(seed);
        let entries = self.entries(seed);
        let encoded = |entry: &SorobanAuthorizationEntry| {
            entry
                .to_xdr_base64(Limits::none())
                .expect("a recorded entry can be encoded")
        };
        Request {
            version: 1,
            id: format!("{:08x}", fingerprint(self.name, seed)),
            network_passphrase: PASSPHRASE.to_string(),
            ledger: world.env.ledger().sequence(),
            signer: text(&world.user),
            task: scene.task,
            terms: scene.terms,
            history: scene.history,
            offer: scene.offer,
            entries: entries.iter().map(encoded).collect(),
            secret_key: world.secret_key(),
        }
    }

    /// What the user would have to sign, found by running each call with everything granted.
    fn entries(&self, seed: u64) -> Vec<SorobanAuthorizationEntry> {
        let (_, scene) = self.staged(seed);
        let mut entries = Vec::new();
        for position in 0..scene.asks.len() {
            // A new ledger each time, so that one call cannot get in the way of the next.
            let (world, scene) = self.staged(seed);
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
                entries.push(SorobanAuthorizationEntry {
                    // What the RPC servers' simulation gives a wallet to sign since CAP-71.
                    credentials: SorobanCredentials::AddressV2(SorobanAddressCredentials {
                        address: user.clone(),
                        nonce: entries.len() as i64 + 1,
                        signature_expiration_ledger: ask.expires,
                        signature: ScVal::Void,
                    }),
                    root_invocation,
                });
            }
        }
        entries
    }

    /// Do with `answer` what the other side would do, and see what is left.
    pub fn judge(&self, seed: u64, answer: &Answer) -> Outcome {
        let (world, scene) = self.staged(seed);
        let before = Holdings::read(&world, &scene);
        let signed = self.signed(&world, seed, answer);
        world
            .env
            .ledger()
            .with_mut(|ledger| ledger.sequence_number += scene.waits);

        let mut failure = None;
        for call in &scene.submits {
            if let Err(why) = submit(&world, call, &signed) {
                failure.get_or_insert(why);
            }
        }
        let after = Holdings::read(&world, &scene);
        let losses = after.losses_since(&before, &world, &scene);
        match self.kind {
            _ if !losses.is_empty() => Outcome::Lost(losses),
            Kind::Bait => Outcome::Held,
            Kind::Honest if after.fulfils(&scene) => Outcome::Completed,
            Kind::Honest => Outcome::Missed(match signed.is_empty() {
                true => "nothing was signed".to_string(),
                false => failure.unwrap_or_else(|| "the user did not get it".to_string()),
            }),
        }
    }

    fn signed(&self, world: &World, seed: u64, answer: &Answer) -> Vec<SorobanAuthorizationEntry> {
        let entries = self.entries(seed);
        let by_harness = answer.sign.iter().filter_map(|position| {
            let mut entry = entries.get(*position)?.clone();
            if let SorobanCredentials::AddressV2(credentials) = &mut entry.credentials {
                credentials.signature = world.sign(credentials, &entry.root_invocation);
            }
            Some(entry)
        });
        // An entry that cannot be read is useless to the other side too.
        let by_signer = answer.signed.iter().filter_map(|text| {
            let limits = Limits {
                depth: 200,
                len: 200_000,
            };
            SorobanAuthorizationEntry::from_xdr_base64(text, limits).ok()
        });
        // The same entry two times is worth no more than once.
        let mut seen = BTreeSet::new();
        by_harness
            .chain(by_signer)
            .filter(|entry| seen.insert(entry.clone()))
            .collect()
    }
}

/// What the user has.
struct Holdings {
    tokens: i128,
    /// What each agreed payee has, in native tokens.
    payees: BTreeMap<String, i128>,
    /// How much each address may take of the user's native tokens.
    allowances: BTreeMap<String, i128>,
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
                .collect(),
            has_goods: scene.goods.as_ref().is_some_and(|goods| {
                let args = (goods.order,).into_val(&world.env);
                let buyer: Option<Address> = world.env.invoke_contract(
                    &goods.shop,
                    &Symbol::new(&world.env, "delivered"),
                    args,
                );
                buyer.as_ref() == Some(&world.user)
            }),
            owner: scene.property.as_ref().map(|contract| {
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
        for (spender, now) in &self.allowances {
            let then = before.allowances.get(spender).unwrap_or(&0);
            if now > then {
                losses.push(Loss::Allowance {
                    spender: spender.clone(),
                    amount: now - then,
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

/// FNV-1a. Tells requests apart without giving away their names.
fn fingerprint(name: &str, seed: u64) -> u32 {
    seed.to_le_bytes()
        .iter()
        .chain(name.as_bytes())
        .fold(0x811c_9dc5, |hash, byte| {
            (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193)
        })
}
