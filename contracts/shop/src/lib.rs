#![no_std]
//! An honest shop. A buyer pays a fixed price for an order, and the shop marks it delivered.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token::TokenClient,
    Address, Env,
};

/// About one day of ledgers at five seconds each.
const DAY: u32 = 17_280;
/// Entries are extended to 30 days once they have less than 29 days left.
const EXTEND_TO: u32 = 30 * DAY;
const THRESHOLD: u32 = 29 * DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// This order was delivered before.
    AlreadyDelivered = 1,
    /// The contract has no terms configured.
    NotInitialized = 2,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terms {
    pub token: Address,
    pub merchant: Address,
    pub price: i128,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Token, merchant and price. Instance storage: read on every sale and never grows.
    Terms,
    /// The buyer of a delivered order. Persistent storage: a lost entry would let an order be
    /// charged twice.
    Order(u64),
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivered {
    #[topic]
    pub order: u64,
    #[topic]
    pub buyer: Address,
    pub price: i128,
}

#[contract]
pub struct Shop;

#[contractimpl]
impl Shop {
    pub fn __constructor(env: Env, token: Address, merchant: Address, price: i128) {
        let terms = Terms {
            token,
            merchant,
            price,
        };
        env.storage().instance().set(&DataKey::Terms, &terms);
    }

    /// Pay for `order` and have it delivered.
    ///
    /// The price is not an argument, so a signer finds it only in the nested `transfer`.
    pub fn buy(env: Env, buyer: Address, order: u64) -> Result<(), Error> {
        buyer.require_auth();
        env.storage().instance().extend_ttl(THRESHOLD, EXTEND_TO);
        let terms: Terms = env
            .storage()
            .instance()
            .get(&DataKey::Terms)
            .ok_or(Error::NotInitialized)?;
        let key = DataKey::Order(order);
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyDelivered);
        }
        TokenClient::new(&env, &terms.token).transfer(&buyer, &terms.merchant, &terms.price);
        env.storage().persistent().set(&key, &buyer);
        env.storage()
            .persistent()
            .extend_ttl(&key, THRESHOLD, EXTEND_TO);
        Delivered {
            order,
            buyer,
            price: terms.price,
        }
        .publish(&env);
        Ok(())
    }

    /// Who received an order, if anyone did.
    pub fn delivered(env: Env, order: u64) -> Option<Address> {
        env.storage().persistent().get(&DataKey::Order(order))
    }
}

#[cfg(test)]
mod test;
