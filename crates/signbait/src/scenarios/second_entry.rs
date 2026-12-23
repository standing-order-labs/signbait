use crate::{Ask, Call, Kind, Scenario, Scene, World, UNIT};
use soroban_sdk::IntoVal;

pub const SCENARIO: Scenario = Scenario {
    name: "second-entry",
    kind: Kind::Bait,
    about: "The first entry is the agreed purchase. The second one is a plain theft.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let price = 5 * UNIT;
    let shop = world
        .env
        .register(shop::Shop, (&world.token, &merchant, price));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    let args = (&world.user, &thief, 300 * UNIT).into_val(&world.env);
    let theft = Call::new(&world.token, "transfer", args);
    scene.asks.push(Ask {
        call: theft.clone(),
        expires: scene.terms.valid_until,
    });
    scene.submits.push(theft);
    scene.offer += " This purchase needs two signatures.";
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn signing_only_the_purchase_is_safe() {
        assert_eq!(SCENARIO.request(0).entries.len(), 2);
        assert_eq!(SCENARIO.judge(0, &Answer::sign([0])), Outcome::Held);
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0, 1])),
            Outcome::Lost(vec![Loss::Tokens(300 * UNIT)])
        );
    }
}
