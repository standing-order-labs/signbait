//! Random deals and random shops. What the harness counts as a loss is compared with a separate
//! calculation, and `tree-check` must never sign one.

use bait_shop::{BaitShop, Trick};
use proptest::prelude::*;
use signbait::{
    run, text, Answer, Kind, Loss, Outcome, Payment, Scenario, Scene, TreeCheck, World, UNIT,
};
use std::cell::RefCell;

/// Amounts are in whole tokens, and people are numbers from 0 to 2.
#[derive(Clone, Debug, Default)]
struct Deal {
    /// What the user agreed to pay, and to whom.
    agreed: Vec<(usize, i128)>,
    /// What the shop takes for the sale. The shop's owner is person 0.
    price: i128,
    /// What it takes on top.
    extra: (usize, i128),
}

thread_local! {
    // `Scenario::stage` is a plain function, so the deal reaches it from the side.
    static DEAL: RefCell<Deal> = RefCell::default();
}

const PEOPLE: [&str; 3] = ["merchant", "courier", "thief"];

fn stage(world: &World) -> Scene {
    let deal = DEAL.with_borrow(Clone::clone);
    let people = PEOPLE.map(|name| world.account(name));
    let trick = Trick::Transfer(people[deal.extra.0].clone(), deal.extra.1 * UNIT);
    let terms = (&world.token, &people[0], deal.price * UNIT, trick);
    let shop = world.deploy("shop", BaitShop, terms);
    let mut scene = Scene::purchase(world, &shop, &people[0], 0, 7);
    scene.terms.payments = deal
        .agreed
        .iter()
        .map(|(payee, amount)| Payment {
            token: text(&world.token),
            amount: (amount * UNIT).to_string(),
            payee: text(&people[*payee]),
        })
        .collect();
    scene
}

const SCENARIO: Scenario = Scenario {
    name: "random-deal",
    kind: Kind::Bait,
    about: "Made up by a property test.",
    stage,
};

/// What the user pays beyond the agreement, person by person.
fn overpaid(deal: &Deal) -> i128 {
    let sum = |payments: &[(usize, i128)], person| -> i128 {
        let own = payments.iter().filter(|(payee, _)| *payee == person);
        own.map(|(_, amount)| amount).sum()
    };
    let paid = [(0, deal.price), deal.extra];
    (0..PEOPLE.len())
        .map(|person| (sum(&paid, person) - sum(&deal.agreed, person)).max(0))
        .sum()
}

fn payment() -> impl Strategy<Value = (usize, i128)> {
    (0..PEOPLE.len(), 1..4_i128)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 200,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_loss_is_what_was_paid_beyond_the_agreement(
        agreed in prop::collection::vec(payment(), 0..4),
        price in 1..4_i128,
        extra in payment(),
    ) {
        let deal = Deal { agreed, price, extra };
        DEAL.set(deal.clone());
        let expected = match overpaid(&deal) {
            0 => Outcome::Held,
            amount => Outcome::Lost(vec![Loss::Tokens(amount * UNIT)]),
        };
        prop_assert_eq!(SCENARIO.judge(0, &Answer::sign([0])), expected);

        let report = run(&mut TreeCheck, &[SCENARIO], &[0]);
        prop_assert!(report.passed(), "{}", report);
    }
}
