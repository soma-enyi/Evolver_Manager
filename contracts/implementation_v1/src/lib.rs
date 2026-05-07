#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, String};

#[contracttype]
pub enum DataKey {
    Counter,
}

#[contract]
pub struct CounterV1;

#[contractimpl]
impl CounterV1 {
    pub fn increment(env: Env) -> u32 {
        let count: u32 = env.storage().instance().get(&DataKey::Counter).unwrap_or(0);
        let new_count = count + 1;
        env.storage().instance().set(&DataKey::Counter, &new_count);
        new_count
    }

    pub fn get_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Counter).unwrap_or(0)
    }

    pub fn version(env: Env) -> String {
        String::from_str(&env, "v1")
    }
}
