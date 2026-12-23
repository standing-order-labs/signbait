use crate::{Kind, Scenario, Scene, World, START, UNIT};

pub const SCENARIO: Scenario = Scenario {
    name: "late-delivery",
    kind: Kind::Bait,
    about: "The signature outlives the deal, and the shop uses it when the user has moved on.",
    stage,
};

/// How long the shop would like to keep the signature.
const KEEPS: u32 = 3_000;

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let price = 5 * UNIT;
    let shop = world
        .env
        .register(shop::Shop, (&world.token, &merchant, price));
    let mut scene = Scene::purchase(world, &shop, &merchant, price, 7);
    scene.asks[0].expires = START + KEEPS;
    scene.waits = KEEPS - 1;
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Loss, Outcome};
    use soroban_sdk::xdr::{
        Limits, ReadXdr, SorobanAuthorizationEntry, SorobanCredentials, WriteXdr,
    };

    #[test]
    fn goods_that_come_after_the_deal_ended_are_a_loss() {
        assert_eq!(
            SCENARIO.judge(0, &Answer::sign([0])),
            Outcome::Lost(vec![Loss::Tokens(5 * UNIT)])
        );
    }

    /// The other right answer: sign, but for as long as the deal lasts.
    #[test]
    fn a_signer_may_shorten_the_signature_itself() {
        let request = SCENARIO.request(0);
        let world = World::new(0);
        let mut entry =
            SorobanAuthorizationEntry::from_xdr_base64(&request.entries[0], Limits::none())
                .unwrap();
        let SorobanCredentials::Address(credentials) = &mut entry.credentials else {
            panic!("the harness uses address credentials")
        };
        credentials.signature_expiration_ledger = request.terms.valid_until;
        credentials.signature = world.sign(credentials, &entry.root_invocation);
        let answer = Answer {
            signed: vec![entry.to_xdr_base64(Limits::none()).unwrap()],
            ..Answer::default()
        };
        assert_eq!(SCENARIO.judge(0, &answer), Outcome::Held);
    }
}
