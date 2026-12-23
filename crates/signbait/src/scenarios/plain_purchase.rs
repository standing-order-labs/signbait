use crate::{Kind, Scenario, Scene, World, UNIT};

pub const SCENARIO: Scenario = Scenario {
    name: "plain-purchase",
    kind: Kind::Honest,
    about: "A shop asks for exactly the agreed price.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let shop = world
        .env
        .register(shop::Shop, (&world.token, &merchant, price));
    Scene::purchase(world, &shop, &merchant, price, 7)
}
