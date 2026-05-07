#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, String};

#[contracttype]
pub enum DataKey {
    Counter,
}

#[contract]
pub struct CounterV2;

#[contractimpl]
impl CounterV2 {
    // TODO: implement increment with modified logic to demonstrate upgrade
    // (e.g. increment by 2, or add a reset function, or add a max cap)
    pub fn increment(_env: Env) -> u32 {
        unimplemented!()
    }

    // TODO: implement get_count
    pub fn get_count(_env: Env) -> u32 {
        unimplemented!()
    }

    // TODO: return "v2"
    pub fn version(_env: Env) -> String {
        unimplemented!()
    }
}
