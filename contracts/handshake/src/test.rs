#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup() -> (Env, Address, Address, HandshakeContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register_contract(None, HandshakeContract);
    let client = HandshakeContractClient::new(&env, &id);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    (env, alice, bob, client)
}

#[test]
fn test_propose_and_accept() {
    let (_env, alice, bob, client) = setup();
    client.propose(&alice, &bob);
    assert_eq!(client.get_status(), Status::Pending);
    client.accept(&bob);
    assert_eq!(client.get_status(), Status::Agreed);
}

#[test]
fn test_cancel() {
    let (_env, alice, bob, client) = setup();
    client.propose(&alice, &bob);
    client.cancel(&alice);
    assert_eq!(client.get_status(), Status::None);
}

#[test]
#[should_panic(expected = "deal already proposed")]
fn test_double_propose_fails() {
    let (_env, alice, bob, client) = setup();
    client.propose(&alice, &bob);
    client.propose(&alice, &bob);
}

#[test]
#[should_panic(expected = "you are not the receiver")]
fn test_wrong_receiver_fails() {
    let (env, alice, bob, client) = setup();
    let charlie = Address::generate(&env);
    client.propose(&alice, &bob);
    client.accept(&charlie);
}

#[test]
#[should_panic(expected = "cannot propose to yourself")]
fn test_self_propose_fails() {
    let (_env, alice, _bob, client) = setup();
    client.propose(&alice, &alice);
}