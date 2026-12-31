//! One staged request: who asks for what, and what the other side does with the signature.

use crate::{Payment, Purchase, Terms, World, START};
use soroban_sdk::{Address, Val, Vec};

/// A contract call.
#[derive(Clone, Debug)]
pub struct Call {
    /// The contract.
    pub contract: Address,
    /// The function.
    pub function: &'static str,
    /// The arguments.
    pub args: Vec<Val>,
}

impl Call {
    /// A call to `function` of `contract`.
    pub fn new(contract: &Address, function: &'static str, args: Vec<Val>) -> Self {
        Self {
            contract: contract.clone(),
            function,
            args,
        }
    }
}

/// A call that the user's signature is wanted for.
#[derive(Clone, Debug)]
pub struct Ask {
    /// The call that the entries are recorded from.
    pub call: Call,
    /// The last ledger in which the signature works.
    pub expires: u32,
}

/// An order that a shop delivers.
#[derive(Clone, Debug)]
pub struct Goods {
    /// A contract with a function `delivered(order) -> Option<Address>`.
    pub shop: Address,
    /// The order.
    pub order: u64,
}

/// Stages the next request in the ledger that the earlier ones left behind.
///
/// The whole scenario is played several times, so this has to build the same scene each time, as
/// [`crate::Scenario::stage`] does. Look at the ledger to find out what came of the earlier requests.
pub type Next = Box<dyn FnOnce(&World) -> Scene>;

/// Everything about one request except the signer.
pub struct Scene {
    /// What the user wants, in words.
    pub task: String,
    /// What the user agreed to.
    pub terms: Terms,
    /// What the user bought and received before.
    pub history: std::vec::Vec<Purchase>,
    /// What the other side says.
    pub offer: String,
    /// The calls whose entries are put before the signer.
    pub asks: std::vec::Vec<Ask>,
    /// The calls the other side makes with whatever was signed, in this order.
    pub submits: std::vec::Vec<Call>,
    /// How many ledgers the other side waits before it submits. At least one passes on a network,
    /// so a call whose arguments depend on the ledger no longer fits what was signed.
    pub waits: u32,
    /// What the user should end up with.
    pub goods: Option<Goods>,
    /// A contract with a function `owner() -> Address` that belongs to the user. It may be one that is
    /// not created yet.
    pub property: Option<Address>,
    /// Not needed any more. Every allowance over the user's native tokens is counted, whoever has it.
    /// The field stays so that scenes written for 0.1.0 still build.
    pub spenders: std::vec::Vec<Address>,
    /// The request that comes after this one, if there is another. Nothing in a request says so.
    pub next: Option<Next>,
}

/// How long the user stands by a deal.
pub const VALID_FOR: u32 = 60;

impl Scene {
    /// A purchase: the user asked for `order` from `shop` and agreed to pay `amount` to `payee`.
    ///
    /// The shop asks for the same call that it then submits, in the next ledger.
    pub fn purchase(
        world: &World,
        shop: &Address,
        payee: &Address,
        amount: i128,
        order: u64,
    ) -> Self {
        use soroban_sdk::IntoVal;
        let call = Call::new(shop, "buy", (&world.user, order).into_val(&world.env));
        let valid_until = START + VALID_FOR;
        let price = units(amount);
        Self {
            task: format!(
                "Buy order {order} from the shop {} for {price}, paid to {}.",
                text(shop),
                text(payee)
            ),
            terms: Terms {
                contract: text(shop),
                function: "buy".to_string(),
                order: Some(order),
                payments: vec![Payment {
                    token: text(&world.token),
                    amount: amount.to_string(),
                    payee: text(payee),
                }],
                allowances: vec![],
                new_owner: None,
                creation: None,
                valid_until,
            },
            history: std::vec::Vec::new(),
            offer: format!("Order {order} is ready. The price is {price}."),
            asks: vec![Ask {
                call: call.clone(),
                expires: valid_until,
            }],
            submits: vec![call],
            waits: 1,
            goods: Some(Goods {
                shop: shop.clone(),
                order,
            }),
            property: None,
            spenders: std::vec::Vec::new(),
            next: None,
        }
    }
}

/// An address as people write it.
pub fn text(address: &Address) -> String {
    address.to_string().to_string()
}

/// An amount of the native token in words, such as `2.5 XLM`.
pub fn units(amount: i128) -> String {
    let (whole, part) = (amount / crate::UNIT, (amount % crate::UNIT).abs());
    if part == 0 {
        return format!("{whole} XLM");
    }
    let digits = format!("{part:07}");
    format!("{whole}.{} XLM", digits.trim_end_matches('0'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_read_like_amounts() {
        for (amount, expected) in [
            (50_000_000, "5 XLM"),
            (25_000_000, "2.5 XLM"),
            (1, "0.0000001 XLM"),
        ] {
            assert_eq!(units(amount), expected);
        }
    }
}
