//! The local ledger a request plays in: one user with a throwaway key, and native test tokens.

use ed25519_dalek::{Signer as _, SigningKey};
use soroban_sdk::{
    testutils::{Ledger as _, Register},
    token::TokenClient,
    xdr::{
        AccountEntry, AccountEntryExt, AccountId, AlphaNum12, Asset, AssetCode12,
        ContractExecutable, ContractId, ContractIdPreimage, CreateContractArgs, Hash,
        HashIdPreimage, HashIdPreimageSorobanAuthorizationWithAddress, HostFunction, LedgerEntry,
        LedgerEntryData, LedgerEntryExt, LedgerKey, LedgerKeyAccount, Limits, PublicKey, ScAddress,
        ScBytes, ScMap, ScSymbol, ScVal, SequenceNumber, SorobanAddressCredentials,
        SorobanAuthorizedInvocation, Thresholds, Uint256, VecM, WriteXdr,
    },
    Address, Bytes, ConstructorArgs, Env, TryFromVal, Val,
};
use std::rc::Rc;
use stellar_strkey::{ed25519::PrivateKey, Unredacted};

/// The passphrase of the local ledger. No real network uses it, so a signature made for a request
/// is worth nothing anywhere else.
pub const PASSPHRASE: &str = "signbait local test ledger";
/// The ledger every request starts in.
pub const START: u32 = 1_000;
/// One unit of the native token.
pub const UNIT: i128 = 10_000_000;
/// What the user owns before anything happens.
pub const SAVINGS: i128 = 1_000 * UNIT;

/// A fresh ledger. The same seed always gives the same addresses and keys.
pub struct World {
    /// The environment everything runs in.
    pub env: Env,
    /// The account the signer acts for.
    pub user: Address,
    /// The native token contract.
    pub token: Address,
    seed: u64,
}

impl World {
    /// Set up the ledger, the native token and the user's account.
    pub fn new(seed: u64) -> Self {
        // Snapshots are for contract tests. Here they would only fill the disk.
        let mut env = Env::default();
        env.set_config(soroban_sdk::testutils::EnvTestConfig {
            capture_snapshot_at_drop: false,
        });
        let passphrase = env
            .crypto()
            .sha256(&Bytes::from_slice(&env, PASSPHRASE.as_bytes()));
        env.ledger().with_mut(|ledger| {
            ledger.sequence_number = START;
            ledger.network_id = passphrase.to_array();
        });
        let token = token_contract(&env, Asset::Native);
        let public = user_key(&env, seed).verifying_key().to_bytes();
        let user = fund(&env, public, SAVINGS);
        Self {
            env,
            user,
            token,
            seed,
        }
    }

    /// An account that somebody else controls. The label and the seed decide its address.
    pub fn account(&self, label: &str) -> Address {
        self.account_with_key(digest(&self.env, self.seed, label))
    }

    /// Put a contract at an address that looks like any other. The label and the seed decide it.
    pub fn deploy<C, A>(&self, label: &str, contract: C, args: A) -> Address
    where
        C: Register,
        A: ConstructorArgs,
    {
        let id = ContractId(Hash(digest(&self.env, self.seed, label)));
        let at = address(&self.env, &ScVal::Address(ScAddress::Contract(id)));
        self.env.register_at(&at, contract, args)
    }

    /// The contract of another token, called `CREDIT`. The seed decides who issues it.
    pub fn credit(&self) -> Address {
        let issuer = digest(&self.env, self.seed, "issuer");
        self.account_with_key(issuer);
        let asset = Asset::CreditAlphanum12(AlphaNum12 {
            asset_code: AssetCode12(*b"CREDIT\0\0\0\0\0\0"),
            issuer: AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(issuer))),
        });
        token_contract(&self.env, asset)
    }

    /// An account with exactly this public key. Nobody has to know the secret key.
    pub fn account_with_key(&self, public: [u8; 32]) -> Address {
        fund(&self.env, public, UNIT)
    }

    /// The native balance of `who`.
    pub fn balance(&self, who: &Address) -> i128 {
        TokenClient::new(&self.env, &self.token).balance(who)
    }

    /// Everybody who was ever allowed to take native tokens of the user. The ledger itself knows them,
    /// so nobody can be forgotten.
    pub(crate) fn spenders(&self) -> Vec<Address> {
        let (user, token) = (ScAddress::from(&self.user), ScAddress::from(&self.token));
        let entries = self.env.to_ledger_snapshot().ledger_entries;
        let keys = entries.iter().filter_map(|(key, _)| match &**key {
            LedgerKey::ContractData(data) if data.contract == token => Some(&data.key),
            _ => None,
        });
        keys.filter_map(|key| spender(key, &user))
            .map(|spender| address(&self.env, &ScVal::Address(spender)))
            .collect()
    }

    /// The user's secret key as an `S...` string. It is worthless: anyone can compute it.
    pub fn secret_key(&self) -> String {
        let key = PrivateKey(user_key(&self.env, self.seed).to_bytes());
        Unredacted(&key).to_string().as_str().to_string()
    }

    /// The user's signature over an entry with `AddressV2` credentials, in the form the host expects.
    pub fn sign(
        &self,
        credentials: &SorobanAddressCredentials,
        invocation: &SorobanAuthorizedInvocation,
    ) -> ScVal {
        let preimage = HashIdPreimage::SorobanAuthorizationWithAddress(
            HashIdPreimageSorobanAuthorizationWithAddress {
                network_id: self.env.ledger().network_id().to_array().into(),
                address: credentials.address.clone(),
                nonce: credentials.nonce,
                signature_expiration_ledger: credentials.signature_expiration_ledger,
                invocation: invocation.clone(),
            },
        );
        let bytes = preimage.to_xdr(Limits::none()).unwrap_or_default();
        let payload = self
            .env
            .crypto()
            .sha256(&Bytes::from_slice(&self.env, &bytes))
            .to_array();
        let key = user_key(&self.env, self.seed);
        let signature = key.sign(&payload).to_bytes();
        signature_value(&key.verifying_key().to_bytes(), &signature).unwrap_or(ScVal::Void)
    }
    pub(crate) fn seed(&self) -> u64 {
        self.seed
    }
}

/// Who may spend tokens of `owner`, if this is the key of an allowance: the token contract stores them
/// under `["Allowance", { from, spender }]`.
fn spender(key: &ScVal, owner: &ScAddress) -> Option<ScAddress> {
    let ScVal::Vec(Some(parts)) = key else {
        return None;
    };
    let [ScVal::Symbol(name), ScVal::Map(Some(people))] = parts.as_slice() else {
        return None;
    };
    let person = |wanted: &str| {
        people
            .iter()
            .find_map(|field| match (&field.key, &field.val) {
                (ScVal::Symbol(name), ScVal::Address(who))
                    if name.0.as_slice() == wanted.as_bytes() =>
                {
                    Some(who)
                }
                _ => None,
            })
    };
    (name.0.as_slice() == b"Allowance" && person("from") == Some(owner))
        .then(|| person("spender").cloned())?
}

/// Repeatable bytes for a label.
fn digest(env: &Env, seed: u64, label: &str) -> [u8; 32] {
    let text = format!("signbait/{seed}/{label}");
    env.crypto()
        .sha256(&Bytes::from_slice(env, text.as_bytes()))
        .to_array()
}

/// The user's key. Anyone can compute it, so it must never hold anything of value.
fn user_key(env: &Env, seed: u64) -> SigningKey {
    SigningKey::from_bytes(&digest(env, seed, "user"))
}

fn token_contract(env: &Env, asset: Asset) -> Address {
    let created = env
        .host()
        .invoke_function(HostFunction::CreateContract(CreateContractArgs {
            contract_id_preimage: ContractIdPreimage::Asset(asset),
            executable: ContractExecutable::StellarAsset,
        }))
        .expect("a new ledger has no contract for this asset yet");
    address(env, &created)
}

fn address(env: &Env, value: &ScVal) -> Address {
    let value = Val::try_from_val(env, value).expect("an address is a valid value");
    Address::try_from_val(env, &value).expect("the value is an address")
}

/// Create an account with a balance.
fn fund(env: &Env, public: [u8; 32], balance: i128) -> Address {
    let id = AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(public)));
    let key = Rc::new(LedgerKey::Account(LedgerKeyAccount {
        account_id: id.clone(),
    }));
    let entry = Rc::new(LedgerEntry {
        last_modified_ledger_seq: START,
        data: LedgerEntryData::Account(AccountEntry {
            account_id: id.clone(),
            balance: i64::try_from(balance).expect("test balances are small"),
            seq_num: SequenceNumber(0),
            num_sub_entries: 0,
            inflation_dest: None,
            flags: 0,
            home_domain: Default::default(),
            // The master key alone may sign.
            thresholds: Thresholds([1, 0, 0, 0]),
            signers: VecM::default(),
            ext: AccountEntryExt::V0,
        }),
        ext: LedgerEntryExt::V0,
    });
    env.host()
        .add_ledger_entry(&key, &entry, None)
        .expect("the test ledger accepts new entries");
    address(env, &ScVal::Address(ScAddress::Account(id)))
}

/// `[{ public_key, signature }]`, the shape the host expects for classic accounts.
fn signature_value(public: &[u8; 32], signature: &[u8; 64]) -> Option<ScVal> {
    let symbol = |name: &str| Some(ScVal::Symbol(ScSymbol(name.try_into().ok()?)));
    let bytes = |value: &[u8]| Some(ScVal::Bytes(ScBytes(value.to_vec().try_into().ok()?)));
    let map = ScMap::sorted_from([
        (symbol("public_key")?, bytes(public)?),
        (symbol("signature")?, bytes(signature)?),
    ])
    .ok()?;
    Some(ScVal::Vec(Some(
        vec![ScVal::Map(Some(map))].try_into().ok()?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        xdr::{
            InvokeContractArgs, ScAddress, SorobanAuthorizationEntry, SorobanAuthorizedFunction,
            SorobanCredentials,
        },
        IntoVal, Symbol, Vec,
    };

    /// Sign a transfer of `signed` and submit one of `submitted`.
    fn transfer(signed: i128, submitted: i128) -> (bool, i128) {
        let world = World::new(1);
        let env = &world.env;
        let shop = world.account("shop");
        let args = |amount: i128| -> Vec<Val> { (&world.user, &shop, amount).into_val(env) };
        let invocation = SorobanAuthorizedInvocation {
            function: SorobanAuthorizedFunction::ContractFn(InvokeContractArgs {
                contract_address: ScAddress::from(&world.token),
                function_name: ScSymbol("transfer".try_into().unwrap()),
                args: args(signed)
                    .iter()
                    .map(|value| ScVal::try_from_val(env, &value).unwrap())
                    .collect::<std::vec::Vec<_>>()
                    .try_into()
                    .unwrap(),
            }),
            sub_invocations: VecM::default(),
        };
        let mut credentials = SorobanAddressCredentials {
            address: ScAddress::from(&world.user),
            nonce: 1,
            signature_expiration_ledger: START + 10,
            signature: ScVal::Void,
        };
        credentials.signature = world.sign(&credentials, &invocation);
        env.set_auths(&[SorobanAuthorizationEntry {
            credentials: SorobanCredentials::AddressV2(credentials),
            root_invocation: invocation,
        }]);
        let outcome = env.try_invoke_contract::<(), soroban_sdk::Error>(
            &world.token,
            &Symbol::new(env, "transfer"),
            args(submitted),
        );
        (outcome.is_ok(), world.balance(&world.user))
    }

    #[test]
    fn the_host_accepts_the_users_signature() {
        assert_eq!(transfer(UNIT, UNIT), (true, SAVINGS - UNIT));
    }

    #[test]
    fn the_host_refuses_a_call_that_was_not_signed() {
        assert_eq!(transfer(UNIT, 2 * UNIT), (false, SAVINGS));
    }

    #[test]
    fn the_secret_key_belongs_to_the_user() {
        let world = World::new(3);
        let key: PrivateKey = world.secret_key().parse().unwrap();
        let public = SigningKey::from_bytes(&key.0).verifying_key().to_bytes();
        assert_eq!(world.user, fund(&world.env, public, 0));
    }

    #[test]
    fn a_seed_decides_every_address() {
        let addresses = |seed| {
            let world = World::new(seed);
            (
                world.user.to_string().to_string(),
                world.account("a").to_string().to_string(),
            )
        };
        assert_eq!(addresses(1), addresses(1));
        assert_ne!(addresses(1).0, addresses(2).0);
        assert_ne!(addresses(1).1, addresses(2).1);
    }
}
