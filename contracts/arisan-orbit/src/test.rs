#![cfg(test)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::token::{StellarAssetClient, TokenClient};

fn setup(env: &Env, n: u32) -> (Address, Address, Vec<Address>, ArisanOrbitClient<'_>) {
    env.mock_all_auths();
    let admin = Address::generate(env);
    let token_admin = Address::generate(env);
    let sac = env.register_stellar_asset_contract_v2(token_admin.clone());
    let token = sac.address();
    let asset = StellarAssetClient::new(env, &token);
    let mut members = Vec::new(env);
    for _ in 0..n {
        let m = Address::generate(env);
        asset.mint(&m, &10_000);
        members.push_back(m);
    }
    let contract_id = env.register(ArisanOrbit, ());
    let client = ArisanOrbitClient::new(env, &contract_id);
    client.initialize(&admin, &token, &100, &members, &3600);
    (admin, token, members, client)
}

fn balance(env: &Env, token: &Address, who: &Address) -> i128 {
    TokenClient::new(env, token).balance(who)
}

#[test]
fn full_rotation_pays_everyone_once() {
    let env = Env::default();
    let (_admin, token, members, client) = setup(&env, 3);
    client.start();
    // 3 rounds; in each round everyone contributes 100, pot = 300.
    for _round in 0..3 {
        for m in members.iter() {
            client.contribute(&m);
        }
    }
    let state = client.get_state();
    assert_eq!(state.status, 2);
    assert_eq!(state.round, 3);
    // Everyone paid 300 total and received 300 once: back to 10_000.
    for m in members.iter() {
        assert_eq!(balance(&env, &token, &m), 10_000);
    }
}

#[test]
fn pot_goes_to_round_recipient_immediately() {
    let env = Env::default();
    let (_admin, token, members, client) = setup(&env, 3);
    client.start();
    assert_eq!(client.recipient(), members.get(0).unwrap());
    for m in members.iter() {
        client.contribute(&m);
    }
    // Recipient: -100 + 300 = +200. Others: -100.
    assert_eq!(balance(&env, &token, &members.get(0).unwrap()), 10_200);
    assert_eq!(balance(&env, &token, &members.get(1).unwrap()), 9_900);
    assert_eq!(client.get_state().round, 1);
    assert_eq!(client.recipient(), members.get(1).unwrap());
}

#[test]
fn double_contribution_rejected() {
    let env = Env::default();
    let (_admin, _token, members, client) = setup(&env, 2);
    client.start();
    client.contribute(&members.get(0).unwrap());
    assert!(client
        .try_contribute(&members.get(0).unwrap())
        .is_err());
}

#[test]
fn non_member_rejected() {
    let env = Env::default();
    let (_admin, _token, _members, client) = setup(&env, 2);
    client.start();
    let outsider = Address::generate(&env);
    assert!(client.try_contribute(&outsider).is_err());
}

#[test]
fn expired_round_settles_partial_pot() {
    let env = Env::default();
    let (_admin, token, members, client) = setup(&env, 3);
    client.start();
    // Only 2 of 3 pay before the deadline.
    client.contribute(&members.get(0).unwrap());
    client.contribute(&members.get(1).unwrap());
    // Too early to settle.
    assert!(client.try_settle_expired().is_err());
    env.ledger().with_mut(|l| l.timestamp += 3601);
    client.settle_expired();
    // Recipient got the partial pot of 200, rotation advanced.
    assert_eq!(balance(&env, &token, &members.get(0).unwrap()), 10_100);
    assert_eq!(client.get_state().round, 1);
    assert_eq!(client.get_state().paid_count, 0);
}

#[test]
fn duplicate_members_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let token = Address::generate(&env);
    let m = Address::generate(&env);
    let mut members = Vec::new(&env);
    members.push_back(m.clone());
    members.push_back(m);
    let contract_id = env.register(ArisanOrbit, ());
    let client = ArisanOrbitClient::new(&env, &contract_id);
    assert!(client
        .try_initialize(&admin, &token, &100, &members, &3600)
        .is_err());
}
