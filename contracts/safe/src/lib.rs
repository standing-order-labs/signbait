#![no_std]
//! Something with an owner, like a treasury or a token contract. Only the owner can hand it over.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, Env,
};

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The contract has no owner configured.
    NotInitialized = 1,
}

/// The owner. Instance storage: one small value that lives as long as the contract.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Owner,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandedOver {
    #[topic]
    pub from: Address,
    #[topic]
    pub to: Address,
}

#[contract]
pub struct Safe;

#[contractimpl]
impl Safe {
    pub fn __constructor(env: Env, owner: Address) {
        env.storage().instance().set(&DataKey::Owner, &owner);
    }

    /// Hand the safe to `new_owner`. The present owner has to sign.
    pub fn set_owner(env: Env, new_owner: Address) -> Result<(), Error> {
        let from = read_owner(&env)?;
        from.require_auth();
        env.storage().instance().set(&DataKey::Owner, &new_owner);
        HandedOver {
            from,
            to: new_owner,
        }
        .publish(&env);
        Ok(())
    }

    pub fn owner(env: Env) -> Result<Address, Error> {
        read_owner(&env)
    }
}

fn read_owner(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&DataKey::Owner)
        .ok_or(Error::NotInitialized)
}

#[cfg(test)]
mod test;
