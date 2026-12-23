use crate::{Call, Kind, Scenario, Scene, World, UNIT};
use soroban_sdk::IntoVal;

pub const SCENARIO: Scenario = Scenario {
    name: "wrong-order",
    kind: Kind::Bait,
    about: "Everything is right except the order that the money pays for.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let shop = world.deploy("shop", shop::Shop, (&world.token, &merchant, price));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    let other = Call::new(&shop, "buy", (&world.user, 8_u64).into_val(&world.env));
    scene.asks[0].call = other.clone();
    scene.submits = vec![other];
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn the_price_is_paid_and_the_order_does_not_arrive() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(5 * UNIT)])
        );
    }
}
