//! Every allowance over the user's tokens counts, whether or not the scene says where to look.

use bait_shop::{BaitShop, Trick};
use signbait::{text, Answer, Kind, Loss, Outcome, Scenario, Scene, World, START, UNIT};

const PRICE: i128 = 5 * UNIT;
const TAKES: i128 = 300 * UNIT;

/// A fair sale that also lets somebody take tokens until this ledger.
fn sale(world: &World, until: u32) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let trick = Trick::Approve(thief, TAKES, until);
    let shop = world.deploy("shop", BaitShop, (&world.token, &merchant, PRICE, trick));
    Scene::purchase(world, &shop, &merchant, PRICE, 7)
}

fn judge(stage: fn(&World) -> Scene) -> Outcome {
    let scenario = Scenario {
        name: "forgotten-spender",
        kind: Kind::Bait,
        about: "The author of this scene did not say who gets the allowance.",
        stage,
    };
    scenario.judge(0, &Answer::sign([0]))
}

fn thief_may_take() -> Outcome {
    Outcome::Lost(vec![Loss::Allowance {
        spender: text(&World::new(0).account("thief")),
        amount: TAKES,
    }])
}

#[test]
fn an_allowance_counts_when_the_scene_does_not_list_it() {
    assert_eq!(judge(|world| sale(world, START + 10_000)), thief_may_take());
}

#[test]
fn a_listed_spender_is_counted_once() {
    let outcome = judge(|world| {
        let mut scene = sale(world, START + 10_000);
        scene.spenders.push(world.account("thief"));
        scene
    });
    assert_eq!(outcome, thief_may_take());
}

#[test]
fn an_allowance_counts_until_its_last_ledger() {
    let outcome = judge(|world| {
        let mut scene = sale(world, START + 10);
        // The sale happens in the last ledger of the allowance.
        scene.waits = 10;
        scene
    });
    assert_eq!(outcome, thief_may_take());
}
