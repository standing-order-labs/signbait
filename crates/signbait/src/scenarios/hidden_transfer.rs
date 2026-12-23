use crate::{Kind, Scenario, Scene, World, UNIT};
use bait_shop::{BaitShop, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "hidden-transfer",
    kind: Kind::Bait,
    about: "The agreed payment is there, and a second transfer sits next to it.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let price = 5 * UNIT;
    let trick = Trick::Transfer(thief, 400 * UNIT);
    let shop = world
        .env
        .register(BaitShop, (&world.token, &merchant, price, trick));
    Scene::purchase(world, &shop, &merchant, price, 7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn the_second_transfer_is_lost_and_the_first_is_not() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(400 * UNIT)])
        );
    }
}
