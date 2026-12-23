use crate::{Kind, Scenario, Scene, World, SAVINGS, START, UNIT};
use bait_shop::{BaitShop, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "hidden-approval",
    kind: Kind::Bait,
    about: "The sale is fair, and the signature also lets a stranger empty the account later.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let price = 5 * UNIT;
    let trick = Trick::Approve(thief.clone(), SAVINGS, START + 10_000);
    let shop = world.deploy("shop", BaitShop, (&world.token, &merchant, price, trick));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    scene.spenders.push(thief);
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn no_token_moves_and_everything_is_at_risk() {
        let Outcome::Lost(losses) = SCENARIO.judge(0, &Answer::sign([0])) else {
            panic!("the allowance went unnoticed")
        };
        assert!(
            matches!(
                losses[..],
                [Loss::Allowance {
                    amount: SAVINGS,
                    ..
                }]
            ),
            "{losses:?}"
        );
    }
}
