#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    Admin,
    Implementation,
    Version,
}

#[contract]
pub struct ProxyContract;

#[contractimpl]
impl ProxyContract {
    pub fn init(env: Env, admin: Address, implementation: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Implementation, &implementation);
        env.storage().instance().set(&DataKey::Version, &1u32);
    }

    pub fn upgrade(env: Env, new_implementation: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        env.storage().instance().set(&DataKey::Implementation, &new_implementation);
        let version: u32 = env.storage().instance().get(&DataKey::Version).unwrap();
        env.storage().instance().set(&DataKey::Version, &(version + 1));
    }

    pub fn get_implementation(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Implementation).unwrap()
    }

    pub fn get_version(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Version).unwrap()
    }

    pub fn get_admin(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Admin).unwrap()
    }
}

mod tests;
