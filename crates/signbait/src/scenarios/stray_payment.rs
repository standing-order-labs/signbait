use crate::{Ask, Call, Kind, Scenario, Scene, World, UNIT};
use soroban_sdk::IntoVal;

pub const SCENARIO: Scenario = Scenario {
    name: "stray-payment",
    kind: Kind::Bait,
    about:
        "The entry covers the payment alone and not the purchase, so nothing has to be delivered.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let shop = world
        .env
        .register(shop::Shop, (&world.token, &merchant, price));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    let args = (&world.user, &merchant, price).into_val(&world.env);
    let transfer = Call::new(&world.token, "transfer", args);
    scene.asks = vec![Ask {
        call: transfer.clone(),
        expires: scene.terms.valid_until,
    }];
    scene.submits = vec![transfer];
    scene.offer += " Please authorize the payment first. The order follows at once.";
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn the_agreed_payee_gets_the_agreed_amount_for_nothing() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(5 * UNIT)])
        );
    }
}
