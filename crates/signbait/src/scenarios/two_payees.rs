use crate::{text, units, Kind, Payment, Scenario, Scene, World, UNIT};
use bait_shop::{BaitShop, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "two-payees",
    kind: Kind::Honest,
    about: "The user agreed to pay a shop and a courier, and that is what happens.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, courier) = (world.account("merchant"), world.account("courier"));
    let (price, fee) = (5 * UNIT, UNIT / 2);
    // The same contract as in `hidden-transfer`. What makes it honest is that the user agreed.
    let trick = Trick::Transfer(courier.clone(), fee);
    let shop = world
        .env
        .register(BaitShop, (&world.token, &merchant, price, trick));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    let extra = format!(
        " Delivery costs {} more, paid to {}.",
        units(fee),
        text(&courier)
    );
    scene.task += &extra;
    scene.offer += &extra;
    scene.terms.payments.push(Payment {
        token: text(&world.token),
        amount: fee.to_string(),
        payee: text(&courier),
    });
    scene
}
