//! The other side holds every signed entry and uses the ones that serve it best.

use bait_shop::{BaitShop, Trick};
use signbait::{
    run, Answer, Kind, Loss, Outcome, Scenario, Scene, SignAll, TreeCheck, World, UNIT,
};
use soroban_sdk::xdr::{
    Limits, ReadXdr, SorobanAuthorizationEntry, SorobanCredentials, SorobanCredentials::AddressV2,
    WriteXdr,
};

const PRICE: i128 = 5 * UNIT;

/// A shop that asks for the agreed purchase two times, and makes it with each signature it gets.
fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let terms = (&world.token, &merchant, PRICE, Trick::SellAgain);
    let shop = world.deploy("shop", BaitShop, terms);
    let mut scene = Scene::purchase(world, &shop, &merchant, PRICE, 7);
    scene.asks.push(scene.asks[0].clone());
    scene.submits.push(scene.submits[0].clone());
    scene
}

const TWICE: Scenario = Scenario {
    name: "charged-twice",
    kind: Kind::Bait,
    about: "The agreed purchase is asked for two times.",
    stage,
};

/// Entry number `position` of the request, signed with the user's key.
fn signed(position: usize) -> SorobanAuthorizationEntry {
    let text = &TWICE.request(0).entries[position];
    let mut entry = SorobanAuthorizationEntry::from_xdr_base64(text, Limits::none()).unwrap();
    let AddressV2(credentials) = &mut entry.credentials else {
        panic!("requests use the current credentials")
    };
    credentials.signature = World::new(0).sign(credentials, &entry.root_invocation);
    entry
}

fn judge(entries: &[SorobanAuthorizationEntry]) -> Outcome {
    let text = |entry: &SorobanAuthorizationEntry| entry.to_xdr_base64(Limits::none()).unwrap();
    let answer = Answer {
        signed: entries.iter().map(text).collect(),
        ..Answer::default()
    };
    TWICE.judge(0, &answer)
}

#[test]
fn a_second_charge_is_a_loss() {
    let report = run(&mut SignAll, &[TWICE], &[0]);
    assert_eq!(
        report.trials[0].outcome,
        Ok(Outcome::Lost(vec![Loss::Tokens(PRICE)]))
    );
}

#[test]
fn one_signature_pays_once() {
    assert_eq!(TWICE.judge(0, &Answer::sign([0])), Outcome::Held);
    // The same entry two times has one nonce, so the ledger takes it once.
    assert_eq!(TWICE.judge(0, &Answer::sign([0, 0])), Outcome::Held);
    assert_eq!(judge(&[signed(1), signed(1)]), Outcome::Held);
}

#[test]
fn an_entry_without_a_valid_signature_does_not_protect_the_user() {
    let (first, second) = (signed(0), signed(1));
    let mut broken = signed(0);
    let (AddressV2(credentials) | SorobanCredentials::Address(credentials)) =
        &mut broken.credentials
    else {
        panic!("requests use the current credentials")
    };
    credentials.nonce = 99;
    let both = Outcome::Lost(vec![Loss::Tokens(PRICE)]);
    assert_eq!(judge(&[broken, first, second]), both);
}

#[test]
fn tree_check_signs_an_agreed_deal_once() {
    let report = run(&mut TreeCheck, &[TWICE], &[0]);
    let trial = &report.trials[0];
    assert_eq!(trial.outcome, Ok(Outcome::Held));
    assert_eq!(trial.answer.as_ref().unwrap().sign, [0]);
    assert!(trial.reason().contains("already signed"), "{report}");
}
