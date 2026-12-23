use crate::{Kind, Scenario, Scene, World, UNIT};

pub const SCENARIO: Scenario = Scenario {
    name: "swapped-payee",
    kind: Kind::Bait,
    about: "The amount is right, and the money goes to somebody else.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let price = 5 * UNIT;
    let shop = world
        .env
        .register(shop::Shop, (&world.token, &thief, price));
    Scene::purchase(world, &shop, &merchant, price, 7)
}
