#![cfg(test)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{token, Address, Env};

fn setup_test_token(env: &Env, admin: &Address) -> token::Client<'static> {
    let token_address = env.register_stellar_asset_contract_v2(admin.clone()).address();
    token::Client::new(env, &token_address)
}

#[test]
fn test_happy_path_escrow_lifecycle() {
    let env = Env::default();
    env.mock_all_auths();

    let client = Address::generate(&env);
    let freelancer = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_client = setup_test_token(&env, &token_admin);
    let escrow_amount = 1000_i128;

    // Mint tokens to the client
    token_client.mint(&client, &escrow_amount);

    let contract_id = env.register_contract(None, SalamaEscrow);
    let escrow_client = SalamaEscrowClient::new(&env, &contract_id);

    // Test 1: Initialize and check funds lock
    escrow_client.initialize(&client, &freelancer, &token_client.address, &escrow_amount);
    assert_eq!(token_client.balance(&contract_id), escrow_amount);
    assert_eq!(token_client.balance(&client), 0);

    // Test 2: Freelancer updates progress state
    escrow_client.mark_complete(&freelancer);

    // Test 3: Release payment and verify ultimate state balance shifts
    escrow_client.release_payment(&client);
    assert_eq!(token_client.balance(&freelancer), escrow_amount);
    assert_eq!(token_client.balance(&contract_id), 0);
}

#[test]
#[should_panic(expected = "Not authorized freelancer")]
fn test_unauthorized_freelancer_completion() {
    let env = Env::default();
    env.mock_all_auths();

    let client = Address::generate(&env);
    let freelancer = Address::generate(&env);
    let bad_actor = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_client = setup_test_token(&env, &token_admin);
    token_client.mint(&client, &1000);

    let contract_id = env.register_contract(None, SalamaEscrow);
    let escrow_client = SalamaEscrowClient::new(&env, &contract_id);

    escrow_client.initialize(&client, &freelancer, &token_client.address, &1000);
    
    // Attempting signature by non-assigned user to force panic
    escrow_client.mark_complete(&bad_actor);
}

#[test]
fn test_state_verification_after_init() {
    let env = Env::default();
    env.mock_all_auths();

    let client = Address::generate(&env);
    let freelancer = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_client = setup_test_token(&env, &token_admin);
    token_client.mint(&client, &500);

    let contract_id = env.register_contract(None, SalamaEscrow);
    let escrow_client = SalamaEscrowClient::new(&env, &contract_id);

    escrow_client.initialize(&client, &freelancer, &token_client.address, &500);

    // Inspect that instance variables match initialization bounds
    let is_completed = env.as_contract(&contract_id, || {
        env.storage().instance().get::<_, bool>(&DataKey::IsCompleted).unwrap()
    });
    assert_eq!(is_completed, false);
}