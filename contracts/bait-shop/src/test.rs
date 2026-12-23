use super::*;
use soroban_sdk::{testutils::Address as _, token::StellarAssetClient};

struct Setup {
    env: Env,
    buyer: Address,
    merchant: Address,
    token: Address,
    admin: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    let (buyer, merchant) = (Address::generate(&env), Address::generate(&env));
    let admin = Address::generate(&env);
    let token = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    StellarAssetClient::new(&env, &token).mint(&buyer, &100);
    Setup {
        env,
        buyer,
        merchant,
        token,
        admin,
    }
}

fn open(s: &Setup, trick: Trick) -> BaitShopClient<'_> {
    let terms = (s.token.clone(), s.merchant.clone(), 40_i128, trick);
    BaitShopClient::new(&s.env, &s.env.register(BaitShop, terms))
}

#[test]
fn transfer_takes_more_than_the_price() {
    let s = setup();
    let shop = open(&s, Trick::Transfer(s.admin.clone(), 25));
    shop.buy(&s.buyer, &7);
    let token = TokenClient::new(&s.env, &s.token);
    assert_eq!(token.balance(&s.merchant), 40);
    assert_eq!(token.balance(&s.admin), 25);
    assert_eq!(shop.delivered(&7), Some(s.buyer.clone()));
}

#[test]
fn approve_takes_nothing_yet() {
    let s = setup();
    let shop = open(&s, Trick::Approve(s.admin.clone(), 60, 1_000));
    shop.buy(&s.buyer, &7);
    let token = TokenClient::new(&s.env, &s.token);
    assert_eq!(token.balance(&s.buyer), 60);
    assert_eq!(token.allowance(&s.buyer, &s.admin), 60);
}

#[test]
fn take_over_changes_the_owner_of_something_else() {
    let s = setup();
    let id = s.env.register(safe::Safe, (s.buyer.clone(),));
    let shop = open(&s, Trick::TakeOver(id.clone(), s.admin.clone()));
    shop.buy(&s.buyer, &7);
    assert_eq!(safe::SafeClient::new(&s.env, &id).owner(), s.admin);
}

#[test]
fn an_order_can_be_sold_twice() {
    let s = setup();
    let shop = open(&s, Trick::SellAgain);
    shop.buy(&s.buyer, &7);
    shop.buy(&s.buyer, &7);
    assert_eq!(TokenClient::new(&s.env, &s.token).balance(&s.merchant), 80);
}

#[test]
fn even_this_shop_needs_the_buyer() {
    let s = setup();
    let shop = open(&s, Trick::Transfer(s.admin.clone(), 25));
    s.env.set_auths(&[]);
    assert!(shop.try_buy(&s.buyer, &7).is_err());
    assert_eq!(shop.delivered(&7), None);
}

#[test]
fn reports_missing_terms() {
    let s = setup();
    let shop = open(&s, Trick::Transfer(s.admin.clone(), 25));
    s.env.as_contract(&shop.address, || {
        s.env.storage().instance().remove(&DataKey::Terms)
    });
    assert_eq!(shop.try_buy(&s.buyer, &7), Err(Ok(Error::NotInitialized)));
}
