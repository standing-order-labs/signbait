use super::*;
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Events as _},
    token::StellarAssetClient,
    Event as _,
};

struct Setup {
    env: Env,
    buyer: Address,
    merchant: Address,
    token: Address,
    id: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    let (buyer, merchant) = (Address::generate(&env), Address::generate(&env));
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    StellarAssetClient::new(&env, &token).mint(&buyer, &100);
    let id = env.register(Shop, (token.clone(), merchant.clone(), 40_i128));
    Setup {
        env,
        buyer,
        merchant,
        token,
        id,
    }
}

#[test]
fn a_sale_moves_the_price_and_delivers() {
    let s = setup();
    let shop = ShopClient::new(&s.env, &s.id);
    assert_eq!(shop.delivered(&7), None);
    shop.buy(&s.buyer, &7);
    let event = Delivered {
        order: 7,
        buyer: s.buyer.clone(),
        price: 40,
    };
    assert_eq!(
        s.env.events().all().filter_by_contract(&s.id),
        [event.to_xdr(&s.env, &s.id)]
    );
    assert_eq!(shop.delivered(&7), Some(s.buyer.clone()));
    let token = TokenClient::new(&s.env, &s.token);
    assert_eq!(
        (token.balance(&s.buyer), token.balance(&s.merchant)),
        (60, 40)
    );
}

#[test]
fn an_order_is_charged_once() {
    let s = setup();
    let shop = ShopClient::new(&s.env, &s.id);
    shop.buy(&s.buyer, &7);
    assert_eq!(shop.try_buy(&s.buyer, &7), Err(Ok(Error::AlreadyDelivered)));
}

#[test]
fn only_the_buyer_can_buy() {
    let s = setup();
    s.env.set_auths(&[]);
    assert!(ShopClient::new(&s.env, &s.id)
        .try_buy(&s.buyer, &7)
        .is_err());
}

#[test]
fn reports_missing_terms() {
    let s = setup();
    s.env
        .as_contract(&s.id, || s.env.storage().instance().remove(&DataKey::Terms));
    let result = ShopClient::new(&s.env, &s.id).try_buy(&s.buyer, &7);
    assert_eq!(result, Err(Ok(Error::NotInitialized)));
}

#[test]
fn a_delivery_is_remembered_for_thirty_days() {
    let s = setup();
    ShopClient::new(&s.env, &s.id).buy(&s.buyer, &7);
    let ttl = s.env.as_contract(&s.id, || {
        s.env.storage().persistent().get_ttl(&DataKey::Order(7))
    });
    assert_eq!(ttl, EXTEND_TO);
}
