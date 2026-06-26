#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Symbol};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Client,
    Freelancer,
    Token,
    Amount,
    IsCompleted,
    IsDisbursed,
}

#[contract]
pub struct SalamaEscrow;

#[contractimpl]
impl SalamaEscrow {
    /// Initializes the escrow agreement with involved parties and asset details
    pub fn initialize(env: Env, client: Address, freelancer: Address, token: Address, amount: i128) {
        assert!(!env.storage().instance().has(&DataKey::Client), "Already initialized");
        assert!(amount > 0, "Amount must be positive");

        env.storage().instance().set(&DataKey::Client, &client);
        env.storage().instance().set(&DataKey::Freelancer, &freelancer);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Amount, &amount);
        env.storage().instance().set(&DataKey::IsCompleted, &false);
        env.storage().instance().set(&DataKey::IsDisbursed, &false);

        // Deposit funds from the client into the contract account immediately upon setup
        let client_token = token::Client::new(&env, &token);
        client_token.transfer(&client, &env.current_contract_address(), &amount);
    }

    /// Called by the freelancer to flag that the work artifacts have been delivered
    pub fn mark_complete(env: Env, freelancer: Address) {
        freelancer.require_auth();
        let stored_freelancer: Address = env.storage().instance().get(&DataKey::Freelancer).unwrap();
        assert!(freelancer == stored_freelancer, "Not authorized freelancer");

        let is_disbursed: bool = env.storage().instance().get(&DataKey::IsDisbursed).unwrap_or(false);
        assert!(!is_disbursed, "Escrow already fully settled");

        env.storage().instance().set(&DataKey::IsCompleted, &true);
    }

    /// Called by the client to approve and release funds to the freelancer
    pub fn release_payment(env: Env, client: Address) {
        client.require_auth();
        let stored_client: Address = env.storage().instance().get(&DataKey::Client).unwrap();
        assert!(client == stored_client, "Not authorized client");

        let is_disbursed: bool = env.storage().instance().get(&DataKey::IsDisbursed).unwrap_or(false);
        assert!(!is_disbursed, "Funds already disbursed");

        let freelancer: Address = env.storage().instance().get(&DataKey::Freelancer).unwrap();
        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let amount: i128 = env.storage().instance().get(&DataKey::Amount).unwrap();

        // Perform settlement transfer
        let client_token = token::Client::new(&env, &token);
        client_token.transfer(&env.current_contract_address(), &freelancer, &amount);

        env.storage().instance().set(&DataKey::IsDisbursed, &true);
    }
}