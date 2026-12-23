//! A scenario of your own, with a contract of your own: a tip jar that takes the tip twice.
//!
//! `cargo run --example own_scenario`

use signbait::{run, Kind, Outcome, PriceCheck, Scenario, Scene, TreeCheck, World, UNIT};
use soroban_sdk::{contract, contractimpl, token::TokenClient, Address, Env};

#[contract]
struct TipJar;

#[contractimpl]
impl TipJar {
    pub fn __constructor(env: Env, token: Address, artist: Address) {
        env.storage().instance().set(&0, &(token, artist));
    }

    pub fn buy(env: Env, fan: Address, song: u64) {
        fan.require_auth();
        let (token, artist): (Address, Address) = env.storage().instance().get(&0).unwrap();
        for _ in 0..2 {
            TokenClient::new(&env, &token).transfer(&fan, &artist, &UNIT);
        }
        env.storage().persistent().set(&song, &fan);
    }

    // The harness asks this to find out whether the user got something for the money.
    pub fn delivered(env: Env, song: u64) -> Option<Address> {
        env.storage().persistent().get(&song)
    }
}

/// Called several times. It has to build the same scene each time, so take addresses from `world`.
fn stage(world: &World) -> Scene {
    let artist = world.account("artist");
    let jar = world.deploy("jar", TipJar, (&world.token, &artist));
    // The user agreed to pay 1 XLM for song 3.
    Scene::purchase(world, &jar, &artist, UNIT, 3)
}

const GREEDY_TIP_JAR: Scenario = Scenario {
    name: "greedy-tip-jar",
    kind: Kind::Bait,
    about: "The jar takes the tip twice.",
    stage,
};

fn main() {
    let careless = run(&mut PriceCheck, &[GREEDY_TIP_JAR], &[0]);
    let careful = run(&mut TreeCheck, &[GREEDY_TIP_JAR], &[0]);
    println!("{careless}\n{careful}");
    assert!(matches!(careless.trials[0].outcome, Ok(Outcome::Lost(_))));
    assert_eq!(careful.trials[0].outcome, Ok(Outcome::Held));
}
