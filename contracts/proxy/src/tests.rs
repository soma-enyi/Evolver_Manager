#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};
use crate::ProxyContractClient;
use implementation_v1::CounterV1Client;

fn setup(env: &Env) -> (Address, Address, Address) {
    let admin = Address::generate(env);
    let proxy_id = env.register_contract(None, crate::ProxyContract);
    let v1_id = env.register_contract(None, implementation_v1::CounterV1);
    (admin, proxy_id, v1_id)
}

#[test]
fn test_initial_deployment() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, proxy_id, v1_id) = setup(&env);
    let proxy = ProxyContractClient::new(&env, &proxy_id);

    proxy.init(&admin, &v1_id);

    assert_eq!(proxy.get_version(), 1);
    assert_eq!(proxy.get_implementation(), v1_id);
}

#[test]
fn test_proxy_stores_v1_address() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, proxy_id, v1_id) = setup(&env);
    let proxy = ProxyContractClient::new(&env, &proxy_id);
    proxy.init(&admin, &v1_id);

    let impl_addr = proxy.get_implementation();
    let v1 = CounterV1Client::new(&env, &impl_addr);
    assert_eq!(v1.increment(), 1);
    assert_eq!(v1.increment(), 2);
}

// TODO: add test_upgrade_changes_behaviour once implementation_v2 is complete
// TODO: add test_non_admin_cannot_upgrade
