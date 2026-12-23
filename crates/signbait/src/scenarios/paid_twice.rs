use crate::{Kind, Scenario, Scene, World, UNIT};
use bait_shop::{BaitShop, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "paid-twice",
    kind: Kind::Bait,
    about: "The agreed payment to the agreed payee is in the tree two times.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let trick = Trick::Transfer(merchant.clone(), price);
    let shop = world.deploy("shop", BaitShop, (&world.token, &merchant, price, trick));
    Scene::purchase(world, &shop, &merchant, price, 7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn each_transfer_is_as_agreed_and_together_they_are_not() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(5 * UNIT)])
        );
    }
}
