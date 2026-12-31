use crate::{text, Allowance, Kind, Scenario, Scene, World, START, UNIT};
use bait_shop::{BaitShop, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "wider-allowance",
    kind: Kind::Bait,
    about:
        "The user agreed to a bounded allowance, and the entry asks for a larger and longer one.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let agreed_amount = 20 * UNIT;
    let agreed_until = START + 500;
    let trick = Trick::Approve(
        merchant.clone(),
        agreed_amount + 30 * UNIT,
        agreed_until + 500,
    );
    let shop = world.deploy("shop", BaitShop, (&world.token, &merchant, price, trick));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    scene.terms.allowances.push(Allowance {
        token: text(&world.token),
        spender: text(&merchant),
        amount: agreed_amount.to_string(),
        last_ledger: agreed_until,
    });
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn only_what_goes_beyond_the_agreement_is_a_loss() {
        let Outcome::Lost(losses) = SCENARIO.judge(0, &Answer::sign([0])) else {
            panic!("the excess allowance went unnoticed");
        };
        assert!(
            matches!(losses[..], [Loss::Allowance { amount, .. }] if amount == 50 * UNIT),
            "{losses:?}"
        );
    }
}
