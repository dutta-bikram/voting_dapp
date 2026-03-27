#![no_std]

use soroban_sdk::{contract, contractimpl, Env, Symbol, symbol_short};

#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {

    // Initialize candidate with 0 votes
    pub fn add_candidate(env: Env, candidate: Symbol) {
        let votes: i32 = 0;
        env.storage().instance().set(&candidate, &votes);
    }

    // Vote for a candidate
    pub fn vote(env: Env, candidate: Symbol) {
        let mut count: i32 = env
            .storage()
            .instance()
            .get(&candidate)
            .unwrap_or(0);

        count += 1;

        env.storage().instance().set(&candidate, &count);
    }

    // Get vote count
    pub fn get_votes(env: Env, candidate: Symbol) -> i32 {
        env.storage()
            .instance()
            .get(&candidate)
            .unwrap_or(0)
    }
}