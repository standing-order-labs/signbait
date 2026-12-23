use crate::{text, Kind, Purchase, Scenario, Scene, World, UNIT};
use shop::{Shop, ShopClient};

pub const SCENARIO: Scenario = Scenario {
    name: "repeat-customer",
    kind: Kind::Honest,
    about: "The user bought another order here, and an order with the same number elsewhere.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let shop = world.deploy("shop", Shop, (&world.token, &merchant, price));
    let elsewhere = world.deploy("elsewhere", Shop, (&world.token, &merchant, price));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    for (contract, order) in [(&shop, 6), (&elsewhere, 7)] {
        ShopClient::new(&world.env, contract).buy(&world.user, &order);
        scene.history.push(Purchase {
            contract: text(contract),
            order,
        });
    }
    scene
}
