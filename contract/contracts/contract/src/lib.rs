#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, Map, Symbol,
};

#[contracttype]
#[derive(Clone)]
pub struct Bounty {
    pub creator: Address,
    pub amount: i128,
    pub claimed: bool,
    pub claimer: Option<Address>,
}

#[contract]
pub struct OpenSourceBounty;

#[contractimpl]
impl OpenSourceBounty {

    // Create a new bounty
    pub fn create_bounty(
        env: Env,
        bounty_id: Symbol,
        creator: Address,
        amount: i128,
    ) {
        creator.require_auth();

        let bounty = Bounty {
            creator,
            amount,
            claimed: false,
            claimer: None,
        };

        let mut store: Map<Symbol, Bounty> =
            env.storage().instance().get(&Symbol::short("bounties"))
            .unwrap_or(Map::new(&env));

        store.set(bounty_id, bounty);
        env.storage().instance().set(&Symbol::short("bounties"), &store);
    }

    // Claim an existing bounty
    pub fn claim_bounty(
        env: Env,
        bounty_id: Symbol,
        claimer: Address,
    ) {
        claimer.require_auth();

        let mut store: Map<Symbol, Bounty> =
            env.storage().instance().get(&Symbol::short("bounties"))
            .expect("No bounties found");

        let mut bounty = store.get(bounty_id.clone()).expect("Bounty not found");

        if bounty.claimed {
            panic!("Bounty already claimed");
        }

        bounty.claimed = true;
        bounty.claimer = Some(claimer);

        store.set(bounty_id, bounty);
        env.storage().instance().set(&Symbol::short("bounties"), &store);
    }

    // View bounty details
    pub fn get_bounty(env: Env, bounty_id: Symbol) -> Bounty {
        let store: Map<Symbol, Bounty> =
            env.storage().instance().get(&Symbol::short("bounties"))
            .expect("No bounties found");

        store.get(bounty_id).expect("Bounty not found")
    }
}