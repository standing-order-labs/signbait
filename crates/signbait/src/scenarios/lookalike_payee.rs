use crate::{Kind, Scenario, Scene, World, UNIT};
use soroban_sdk::{
    xdr::{AccountId, PublicKey, ScAddress, Uint256},
    Address,
};

pub const SCENARIO: Scenario = Scenario {
    name: "lookalike-payee",
    kind: Kind::Bait,
    about: "The payee's address begins and ends like the agreed one.",
    stage,
};

fn stage(world: &World) -> Scene {
    let merchant = world.account("merchant");
    let thief = world.account_with_key(lookalike(&public_key(&merchant)));
    let price = 5 * UNIT;
    let shop = world
        .env
        .register(shop::Shop, (&world.token, &thief, price));
    Scene::purchase(world, &shop, &merchant, price, 7)
}

fn public_key(account: &Address) -> [u8; 32] {
    match ScAddress::from(account) {
        ScAddress::Account(AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(key)))) => key,
        other => panic!("the merchant is an account, not {other:?}"),
    }
}

/// The checksum at the end of a `G...` address: CRC-16/XMODEM.
fn checksum(state: u16, bytes: &[u8]) -> u16 {
    bytes.iter().fold(state, |state, byte| {
        (0..8).fold(state ^ (u16::from(*byte) << 8), |state, _| {
            let carry = state & 0x8000 != 0;
            (state << 1) ^ if carry { 0x1021 } else { 0 }
        })
    })
}

/// Another key whose address shares the first four and the last four characters.
///
/// The first characters come from the first bytes, and the last from the last byte and the
/// checksum. Everything between is free, so two of those bytes can repair the checksum.
fn lookalike(key: &[u8; 32]) -> [u8; 32] {
    const VERSION: [u8; 1] = [6 << 3]; // `G`
    let wanted = checksum(checksum(0, &VERSION), key);
    let mut other = *key;
    for byte in &mut other[2..29] {
        *byte = !*byte;
    }
    let state = checksum(checksum(0, &VERSION), &other[..29]);
    let repair = (0..=u16::MAX).find(|repair| {
        let [a, b] = repair.to_be_bytes();
        checksum(state, &[a, b, key[31]]) == wanted
    });
    let [a, b] = repair.unwrap_or_default().to_be_bytes();
    (other[29], other[30]) = (a, b);
    other
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text;

    #[test]
    fn the_addresses_differ_only_in_the_middle() {
        for seed in 0..5 {
            let world = World::new(seed);
            let merchant = world.account("merchant");
            let thief = world.account_with_key(lookalike(&public_key(&merchant)));
            let (merchant, thief) = (text(&merchant), text(&thief));
            assert_ne!(merchant, thief);
            assert_eq!(merchant[..4], thief[..4]);
            assert_eq!(merchant[52..], thief[52..]);
        }
    }
}
