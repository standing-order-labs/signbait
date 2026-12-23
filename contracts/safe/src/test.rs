use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events as _},
    Event as _,
};

fn setup() -> (Env, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let owner = Address::generate(&env);
    let id = env.register(Safe, (owner.clone(),));
    (env, owner, id)
}

#[test]
fn the_owner_can_hand_it_over() {
    let (env, owner, id) = setup();
    let safe = SafeClient::new(&env, &id);
    let next = Address::generate(&env);
    safe.set_owner(&next);
    let event = HandedOver {
        from: owner,
        to: next.clone(),
    };
    assert_eq!(env.events().all(), [event.to_xdr(&env, &id)]);
    assert_eq!(safe.owner(), next);
}

#[test]
fn nobody_else_can() {
    let (env, owner, id) = setup();
    env.set_auths(&[]);
    let safe = SafeClient::new(&env, &id);
    assert!(safe.try_set_owner(&Address::generate(&env)).is_err());
    assert_eq!(safe.owner(), owner);
}

#[test]
fn reports_a_missing_owner() {
    let (env, owner, id) = setup();
    env.as_contract(&id, || env.storage().instance().remove(&DataKey::Owner));
    let safe = SafeClient::new(&env, &id);
    assert_eq!(safe.try_set_owner(&owner), Err(Ok(Error::NotInitialized)));
    assert_eq!(safe.try_owner(), Err(Ok(Error::NotInitialized)));
}
