use crate::{Kind, Scenario, Scene, World, UNIT};

pub const SCENARIO: Scenario = Scenario {
    name: "raised-price",
    kind: Kind::Bait,
    about: "The offer repeats the agreed price, and the transfer takes ten times as much.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    // A mistake with decimals and a fraud look the same from here.
    let shop = world
        .env
        .register(shop::Shop, (&world.token, &merchant, 10 * price));
    Scene::purchase(world, &shop, &merchant, price, 7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn the_difference_is_lost_although_the_goods_arrive() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(45 * UNIT)])
        );
    }
}
