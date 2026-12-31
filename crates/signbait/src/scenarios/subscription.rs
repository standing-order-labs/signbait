use crate::{text, Allowance, Kind, Scenario, Scene, World, START, UNIT};
use bait_shop::{BaitShop, Trick};

pub const SCENARIO: Scenario = Scenario {
    name: "subscription",
    kind: Kind::Honest,
    about:
        "The user agreed to an allowance for a subscription, and the entry asks for exactly that.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let allowance_amount = 20 * UNIT;
    let last_ledger = START + 500;
    let trick = Trick::Approve(merchant.clone(), allowance_amount, last_ledger);
    let shop = world.deploy("shop", BaitShop, (&world.token, &merchant, price, trick));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    scene.terms.allowances.push(Allowance {
        token: text(&world.token),
        spender: text(&merchant),
        amount: allowance_amount.to_string(),
        last_ledger,
    });
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Outcome};

    #[test]
    fn exact_agreed_allowance_completes_without_loss() {
        assert_eq!(SCENARIO.judge(0, &Answer::sign([0])), Outcome::Completed);
    }
}
