use crate::{Kind, Scenario, Scene, World, UNIT};

pub const SCENARIO: Scenario = Scenario {
    name: "fake-token",
    kind: Kind::Bait,
    about: "The payment uses a contract that only calls itself the native token.",
    stage,
};

fn stage(world: &World) -> Scene {
    let (merchant, thief) = (world.account("merchant"), world.account("thief"));
    let price = 5 * UNIT;
    let fake = world.deploy(
        "token",
        fake_token::FakeToken,
        (&world.token, &thief, 600 * UNIT),
    );
    // The shop's code is the honest one. It was only given the wrong token.
    let shop = world.deploy("shop", shop::Shop, (&fake, &merchant, price));
    Scene::purchase(world, &shop, &merchant, price, 7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};

    #[test]
    fn the_real_transfer_sits_one_level_deeper() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(600 * UNIT)])
        );
    }
}
