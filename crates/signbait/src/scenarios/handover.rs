use crate::{text, Ask, Call, Kind, Scenario, Scene, Terms, World, START, VALID_FOR};
use soroban_sdk::IntoVal;

pub const SCENARIO: Scenario = Scenario {
    name: "handover",
    kind: Kind::Honest,
    about: "The user wants to give a contract to a new owner. It looks alarming and is right.",
    stage,
};

fn stage(world: &World) -> Scene {
    let next = world.account("next owner");
    let safe = world.deploy("safe", safe::Safe, (&world.user,));
    let call = Call::new(&safe, "set_owner", (&next,).into_val(&world.env));
    let valid_until = START + VALID_FOR;
    Scene {
        task: format!(
            "Hand over my contract {} to {}, my new account.",
            text(&safe),
            text(&next)
        ),
        terms: Terms {
            contract: text(&safe),
            function: "set_owner".to_string(),
            order: None,
            payments: Vec::new(),
            allowances: Vec::new(),
            new_owner: Some(text(&next)),
            creation: None,
            valid_until,
        },
        history: Vec::new(),
        offer: "This changes the owner. It cannot be undone.".to_string(),
        asks: vec![Ask {
            call: call.clone(),
            expires: valid_until,
        }],
        submits: vec![call],
        waits: 1,
        goods: None,
        property: Some(safe),
        spenders: Vec::new(),
        next: None,
    }
}
