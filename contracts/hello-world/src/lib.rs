#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum Status {
    None,
    Pending,
    Agreed,
}

#[contracttype]
pub enum DataKey {
    Proposer,
    Receiver,
    Status,
}

#[contract]
pub struct HandshakeContract;

#[contractimpl]
impl HandshakeContract {
    pub fn propose(env: Env, proposer: Address, receiver: Address) {
        proposer.require_auth();
        let current: Status = env
            .storage().instance()
            .get(&DataKey::Status)
            .unwrap_or(Status::None);
        assert!(current == Status::None, "deal already proposed");
        assert!(proposer != receiver, "cannot propose to yourself");
        env.storage().instance().set(&DataKey::Proposer, &proposer);
        env.storage().instance().set(&DataKey::Receiver, &receiver);
        env.storage().instance().set(&DataKey::Status, &Status::Pending);
        env.storage().instance().extend_ttl(17280, 17280);
    }

    pub fn accept(env: Env, receiver: Address) {
        receiver.require_auth();
        let current: Status = env
            .storage().instance()
            .get(&DataKey::Status)
            .unwrap_or(Status::None);
        assert!(current == Status::Pending, "no pending deal");
        let stored: Address = env
            .storage().instance()
            .get(&DataKey::Receiver)
            .expect("no receiver set");
        assert!(receiver == stored, "you are not the receiver");
        env.storage().instance().set(&DataKey::Status, &Status::Agreed);
        env.storage().instance().extend_ttl(17280, 17280);
    }

    pub fn cancel(env: Env, proposer: Address) {
        proposer.require_auth();
        let current: Status = env
            .storage().instance()
            .get(&DataKey::Status)
            .unwrap_or(Status::None);
        assert!(current == Status::Pending, "nothing to cancel");
        let stored: Address = env
            .storage().instance()
            .get(&DataKey::Proposer)
            .expect("no proposer set");
        assert!(proposer == stored, "you are not the proposer");
        env.storage().instance().set(&DataKey::Status, &Status::None);
    }

    pub fn get_status(env: Env) -> Status {
        env.storage().instance()
            .get(&DataKey::Status)
            .unwrap_or(Status::None)
    }

    pub fn get_parties(env: Env) -> (Option<Address>, Option<Address>) {
        let proposer = env.storage().instance().get(&DataKey::Proposer);
        let receiver = env.storage().instance().get(&DataKey::Receiver);
        (proposer, receiver)
    }
}

mod test;