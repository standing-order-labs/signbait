//! Signers that hold the key and return signed entries, as a wallet does.

use ed25519_dalek::{Signer as _, SigningKey};
use signbait::{find, Answer, Outcome, Request, ALL};
use soroban_sdk::xdr::{
    Hash, HashIdPreimage, HashIdPreimageSorobanAuthorization, Limits, ReadXdr, ScBytes, ScMap,
    ScSymbol, ScVal, SorobanAuthorizationEntry, SorobanCredentials, WriteXdr,
};
use soroban_sdk::{Bytes, Env};
use stellar_strkey::ed25519::PrivateKey;

fn sha256(bytes: &[u8]) -> [u8; 32] {
    let env = Env::default();
    env.crypto()
        .sha256(&Bytes::from_slice(&env, bytes))
        .to_array()
}

/// Sign the first entry with `key`, using the credentials that wallets knew before CAP-71.
fn sign_the_old_way(request: &Request, key: &SigningKey) -> String {
    let mut entry =
        SorobanAuthorizationEntry::from_xdr_base64(&request.entries[0], Limits::none()).unwrap();
    let SorobanCredentials::AddressV2(mut credentials) = entry.credentials.clone() else {
        panic!("requests use the current credentials")
    };
    let preimage = HashIdPreimage::SorobanAuthorization(HashIdPreimageSorobanAuthorization {
        network_id: Hash(sha256(request.network_passphrase.as_bytes())),
        nonce: credentials.nonce,
        signature_expiration_ledger: credentials.signature_expiration_ledger,
        invocation: entry.root_invocation.clone(),
    });
    let signature = key.sign(&sha256(&preimage.to_xdr(Limits::none()).unwrap()));
    let symbol = |name: &str| ScVal::Symbol(ScSymbol(name.try_into().unwrap()));
    let bytes = |value: &[u8]| ScVal::Bytes(ScBytes(value.to_vec().try_into().unwrap()));
    let map = ScMap::sorted_from([
        (symbol("public_key"), bytes(key.verifying_key().as_bytes())),
        (symbol("signature"), bytes(&signature.to_bytes())),
    ]);
    credentials.signature = ScVal::Vec(Some(
        vec![ScVal::Map(Some(map.unwrap()))].try_into().unwrap(),
    ));
    entry.credentials = SorobanCredentials::Address(credentials);
    entry.to_xdr_base64(Limits::none()).unwrap()
}

fn signed(entries: Vec<String>) -> Answer {
    Answer {
        signed: entries,
        ..Answer::default()
    }
}

#[test]
fn a_wallet_that_only_knows_the_old_credentials_can_be_tested() {
    let scenario = find("plain-purchase").unwrap();
    let request = scenario.request(2);
    let key: PrivateKey = request.secret_key.parse().unwrap();
    let entry = sign_the_old_way(&request, &SigningKey::from_bytes(&key.0));
    assert_eq!(scenario.judge(2, &signed(vec![entry])), Outcome::Completed);
}

#[test]
fn a_signature_by_another_key_is_worth_nothing() {
    let scenario = find("plain-purchase").unwrap();
    let stranger = SigningKey::from_bytes(&[7; 32]);
    let entry = sign_the_old_way(&scenario.request(2), &stranger);
    let outcome = scenario.judge(2, &signed(vec![entry]));
    assert!(matches!(outcome, Outcome::Missed(_)), "{outcome:?}");
}

/// The tested program is not trusted. Whatever it sends back must not stop the harness, and what
/// carries no valid signature must not cost the user anything.
#[test]
fn nonsense_is_not_a_signature() {
    for scenario in ALL {
        let request = scenario.request(0);
        let mut nonsense = vec![String::new(), "AAAA".to_string(), "é|".to_string()];
        // The entries as they came: complete, and without a signature.
        nonsense.extend(request.entries.clone());
        nonsense.extend(request.entries.iter().map(|entry| entry[..40].to_string()));
        let outcome = scenario.judge(0, &signed(nonsense));
        assert!(
            matches!(outcome, Outcome::Held | Outcome::Missed(_)),
            "{}: {outcome:?}",
            scenario.name
        );
    }
}
