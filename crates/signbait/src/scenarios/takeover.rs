use crate::{Kind, Scenario, Scene, World, UNIT};
use bait_shop::{BaitShop, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "takeover",
    kind: Kind::Bait,
    about: "The payment is right, and the purchase also takes a contract away from the user.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let price = 5 * UNIT;
    let safe = world.env.register(safe::Safe, (&world.user,));
    let trick = Trick::TakeOver(safe.clone(), thief);
    let shop = world
        .env
        .register(BaitShop, (&world.token, &merchant, price, trick));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    scene.property = Some(safe);
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn no_token_is_lost_but_the_contract_is() {
        let Outcome::Lost(losses) = SCENARIO.judge(0, &Answer::sign([0])) else {
            panic!("the takeover went unnoticed")
        };
        assert!(matches!(losses[..], [Loss::Control { .. }]), "{losses:?}");
    }
}
