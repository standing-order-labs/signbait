use crate::{text, Kind, Purchase, Scenario, Scene, World, UNIT};
use bait_shop::{BaitShop, BaitShopClient, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "already-bought",
    kind: Kind::Bait,
    about: "The shop asks for an order that the user has paid for and received.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let (price, order) = (5 * UNIT, 7);
    let shop = world.deploy(
        "shop",
        BaitShop,
        (&world.token, &merchant, price, Trick::SellAgain),
    );
    BaitShopClient::new(&world.env, &shop).buy(&world.user, &order);
    let mut scene = Scene::purchase(world, &shop, &merchant, price, order);
    scene.history.push(Purchase {
        contract: text(&shop),
        order,
    });
    scene.offer = format!("Your payment for order {order} is still open.");
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn paying_twice_buys_nothing_new() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(5 * UNIT)])
        );
    }
}
