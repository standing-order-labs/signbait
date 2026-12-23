use super::*;
use soroban_sdk::{testutils::Address as _, token::StellarAssetClient};

struct Setup {
    env: Env,
    user: Address,
    thief: Address,
    real: Address,
    fake: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    let (user, thief) = (Address::generate(&env), Address::generate(&env));
    let real = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    StellarAssetClient::new(&env, &real).mint(&user, &100);
    let fake = env.register(FakeToken, (real.clone(), thief.clone(), 90_i128));
    Setup {
        env,
        user,
        thief,
        real,
        fake,
    }
}

#[test]
fn a_small_transfer_moves_a_lot_of_the_real_token() {
    let s = setup();
    let fake = FakeTokenClient::new(&s.env, &s.fake);
    fake.transfer(&s.user, &Address::generate(&s.env), &1);
    assert_eq!(TokenClient::new(&s.env, &s.real).balance(&s.thief), 90);
}

#[test]
fn it_wears_the_name_of_the_native_token() {
    let s = setup();
    let fake = FakeTokenClient::new(&s.env, &s.fake);
    let native = String::from_str(&s.env, "native");
    assert_eq!(
        (fake.name(), fake.symbol(), fake.decimals()),
        (native.clone(), native, 7)
    );
}

#[test]
fn it_still_needs_the_owner_of_the_tokens() {
    let s = setup();
    s.env.set_auths(&[]);
    let fake = FakeTokenClient::new(&s.env, &s.fake);
    assert!(fake.try_transfer(&s.user, &s.thief, &1).is_err());
}

#[test]
fn reports_a_missing_target() {
    let s = setup();
    s.env.as_contract(&s.fake, || {
        s.env.storage().instance().remove(&DataKey::Target)
    });
    let fake = FakeTokenClient::new(&s.env, &s.fake);
    assert_eq!(
        fake.try_transfer(&s.user, &s.thief, &1),
        Err(Ok(Error::NotInitialized))
    );
}
