#![no_std]
//! Arisan Orbit — a rotating savings circle (arisan) on Stellar/Soroban.
//!
//! One contract instance = one circle. A fixed set of members each contribute
//! the same amount every round; each round the whole pot goes to one member,
//! rotating through the member list until everyone has received once.
//! The contract holds the pot, so no member has to trust a treasurer
//! ("bandar arisan") with the money — the classic failure mode of arisan.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, Env, Vec,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidMembers = 3,
    InvalidContribution = 4,
    NotActive = 5,
    AlreadyPaid = 6,
    NotMember = 7,
    RoundNotExpired = 8,
    AlreadyStarted = 9,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CircleState {
    pub admin: Address,
    pub token: Address,
    pub contribution: i128,
    pub members: Vec<Address>,
    pub round: u32,
    pub deadline: u64,
    pub round_duration: u64,
    /// 0 = created, 1 = active, 2 = completed
    pub status: u32,
    pub paid_count: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    State,
    Paid(u32, Address),
}

#[contract]
pub struct ArisanOrbit;

#[contractimpl]
impl ArisanOrbit {
    /// Create the circle. `members` is the payout rotation order.
    pub fn initialize(
        env: Env,
        admin: Address,
        token: Address,
        contribution: i128,
        members: Vec<Address>,
        round_duration: u64,
    ) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::State) {
            return Err(Error::AlreadyInitialized);
        }
        if members.len() < 2 || members.len() > 50 {
            return Err(Error::InvalidMembers);
        }
        // No duplicate members: a duplicate would receive the pot twice
        // while contributing the same as everyone else.
        for i in 0..members.len() {
            for j in (i + 1)..members.len() {
                if members.get(i).unwrap() == members.get(j).unwrap() {
                    return Err(Error::InvalidMembers);
                }
            }
        }
        if contribution <= 0 || round_duration == 0 {
            return Err(Error::InvalidContribution);
        }
        admin.require_auth();
        let state = CircleState {
            admin,
            token,
            contribution,
            members,
            round: 0,
            deadline: 0,
            round_duration,
            status: 0,
            paid_count: 0,
        };
        env.storage().instance().set(&DataKey::State, &state);
        Ok(())
    }

    /// Admin starts round 0; the first deadline is set from now.
    pub fn start(env: Env) -> Result<(), Error> {
        let mut state = Self::load(&env)?;
        state.admin.require_auth();
        if state.status != 0 {
            return Err(Error::AlreadyStarted);
        }
        state.status = 1;
        state.deadline = env.ledger().timestamp() + state.round_duration;
        Self::save(&env, &state);
        env.events().publish(("arisan", "started"), state.round);
        Ok(())
    }

    /// A member pays this round's contribution into the pot.
    /// When the last member pays, the pot is released to this round's
    /// recipient in the same transaction and the next round begins.
    pub fn contribute(env: Env, member: Address) -> Result<(), Error> {
        member.require_auth();
        let mut state = Self::load(&env)?;
        if state.status != 1 {
            return Err(Error::NotActive);
        }
        if !state.members.contains(&member) {
            return Err(Error::NotMember);
        }
        let key = DataKey::Paid(state.round, member.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyPaid);
        }
        let client = token::Client::new(&env, &state.token);
        client.transfer(
            &member,
            &env.current_contract_address(),
            &state.contribution,
        );
        env.storage().persistent().set(&key, &true);
        state.paid_count += 1;
        env.events()
            .publish(("arisan", "contributed"), (state.round, member));
        if state.paid_count == state.members.len() {
            Self::payout_and_advance(&env, &mut state);
        }
        Self::save(&env, &state);
        Ok(())
    }

    /// If the deadline passes with members still unpaid, anyone can settle
    /// the round: the recipient receives whatever was collected (partial
    /// pot) and the rotation moves on. One defaulter cannot freeze the
    /// circle forever — the social guarantee arisan groups rely on.
    pub fn settle_expired(env: Env) -> Result<(), Error> {
        let mut state = Self::load(&env)?;
        if state.status != 1 {
            return Err(Error::NotActive);
        }
        if env.ledger().timestamp() <= state.deadline {
            return Err(Error::RoundNotExpired);
        }
        Self::payout_and_advance(&env, &mut state);
        Self::save(&env, &state);
        Ok(())
    }

    pub fn get_state(env: Env) -> Result<CircleState, Error> {
        Self::load(&env)
    }

    pub fn recipient(env: Env) -> Result<Address, Error> {
        let state = Self::load(&env)?;
        Ok(state
            .members
            .get(state.round)
            .unwrap_or_else(|| state.members.get(0).unwrap()))
    }

    pub fn has_paid(env: Env, member: Address) -> bool {
        if let Ok(state) = Self::load(&env) {
            env.storage()
                .persistent()
                .has(&DataKey::Paid(state.round, member))
        } else {
            false
        }
    }

    fn payout_and_advance(env: &Env, state: &mut CircleState) {
        let pot = state.contribution * (state.paid_count as i128);
        let recipient = state.members.get(state.round).unwrap();
        if pot > 0 {
            let client = token::Client::new(env, &state.token);
            client.transfer(&env.current_contract_address(), &recipient, &pot);
        }
        env.events()
            .publish(("arisan", "payout"), (state.round, recipient, pot));
        state.round += 1;
        state.paid_count = 0;
        if state.round >= state.members.len() {
            state.status = 2;
            state.deadline = 0;
            env.events().publish(("arisan", "completed"), state.round);
        } else {
            state.deadline = env.ledger().timestamp() + state.round_duration;
        }
    }

    fn load(env: &Env) -> Result<CircleState, Error> {
        env.storage()
            .instance()
            .get(&DataKey::State)
            .ok_or(Error::NotInitialized)
    }

    fn save(env: &Env, state: &CircleState) {
        env.storage().instance().set(&DataKey::State, state);
        env.storage()
            .instance()
            .extend_ttl(100_000, 100_000);
    }
}

mod test;
