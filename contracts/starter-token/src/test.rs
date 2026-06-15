#![cfg(test)]

extern crate std;

use super::*;
use soroban_sdk::{
    testutils::{
        storage::{Instance as _, Persistent as _},
        Address as _, EnvTestConfig, Ledger as _,
    },
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

const TOTAL_SUPPLY: i128 = 1_000;
const XLM_PRICE: i128 = 50;
const TOKENS_PER_PURCHASE: i128 = 100;
const APPROVAL_EXPIRATION_LEDGER: u32 = 6_000_000;

struct TestContext {
    env: Env,
    admin: Address,
    buyer: Address,
    contract_id: Address,
    xlm_asset: Address,
    wrong_asset: Address,
}

fn setup(total_supply: i128) -> TestContext {
    let env = Env::new_with_config(EnvTestConfig {
        capture_snapshot_at_drop: false,
    });
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let contract_id = env.register(Contract, ());

    let xlm_asset = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let wrong_asset = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();

    let client = ContractClient::new(&env, &contract_id);
    client.initialize(
        &admin,
        &xlm_asset,
        &total_supply,
        &XLM_PRICE,
        &TOKENS_PER_PURCHASE,
    );

    let xlm_client = StellarAssetClient::new(&env, &xlm_asset);
    xlm_client.mint(&buyer, &(XLM_PRICE * 10));
    xlm_client.approve(
        &buyer,
        &contract_id,
        &(XLM_PRICE * 10),
        &APPROVAL_EXPIRATION_LEDGER,
    );

    let wrong_asset_client = StellarAssetClient::new(&env, &wrong_asset);
    wrong_asset_client.mint(&buyer, &(XLM_PRICE * 10));
    wrong_asset_client.approve(
        &buyer,
        &contract_id,
        &(XLM_PRICE * 10),
        &APPROVAL_EXPIRATION_LEDGER,
    );

    TestContext {
        env,
        admin,
        buyer,
        contract_id,
        xlm_asset,
        wrong_asset,
    }
}

#[test]
fn initialize_sets_supply_and_purchase_config() {
    let context = setup(TOTAL_SUPPLY);
    let client = ContractClient::new(&context.env, &context.contract_id);

    let config = client.config();

    assert_eq!(config.admin, context.admin);
    assert_eq!(config.xlm_asset, context.xlm_asset);
    assert_eq!(config.total_supply, TOTAL_SUPPLY);
    assert_eq!(config.remaining_supply, TOTAL_SUPPLY);
    assert_eq!(config.xlm_price, XLM_PRICE);
    assert_eq!(config.tokens_per_purchase, TOKENS_PER_PURCHASE);
    assert_eq!(client.balance(&context.buyer), 0);
}

#[test]
fn initialize_renews_config_and_instance_ttl() {
    let context = setup(TOTAL_SUPPLY);
    let current_ledger = context.env.ledger().sequence();

    context
        .env
        .ledger()
        .set_sequence_number(current_ledger + STORAGE_TTL_BUMP - STORAGE_TTL_THRESHOLD + 5);

    let (config_ttl_before, instance_ttl_before) =
        context.env.as_contract(&context.contract_id, || {
            (
                context.env.storage().persistent().get_ttl(&DataKey::Config),
                context.env.storage().instance().get_ttl(),
            )
        });

    assert!(config_ttl_before < STORAGE_TTL_THRESHOLD);
    assert!(instance_ttl_before < STORAGE_TTL_THRESHOLD);

    let client = ContractClient::new(&context.env, &context.contract_id);
    let _ = client.config();

    let (config_ttl_after, instance_ttl_after) =
        context.env.as_contract(&context.contract_id, || {
            (
                context.env.storage().persistent().get_ttl(&DataKey::Config),
                context.env.storage().instance().get_ttl(),
            )
        });

    assert_eq!(config_ttl_after, STORAGE_TTL_BUMP);
    assert_eq!(instance_ttl_after, STORAGE_TTL_BUMP);
}

#[test]
fn supply_cannot_grow_after_init() {
    let context = setup(TOTAL_SUPPLY);
    let client = ContractClient::new(&context.env, &context.contract_id);

    let config_before = client.config();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.initialize(
            &context.admin,
            &context.xlm_asset,
            &(TOTAL_SUPPLY + TOKENS_PER_PURCHASE),
            &XLM_PRICE,
            &TOKENS_PER_PURCHASE,
        )
    }));

    assert!(result.is_err());
    assert_eq!(client.config(), config_before);
}

#[test]
fn exact_price_purchase_succeeds_and_updates_balances() {
    let context = setup(TOTAL_SUPPLY);
    let client = ContractClient::new(&context.env, &context.contract_id);
    let xlm_client = TokenClient::new(&context.env, &context.xlm_asset);

    let admin_xlm_before = xlm_client.balance(&context.admin);
    let buyer_xlm_before = xlm_client.balance(&context.buyer);

    let purchased = client.buy(&context.buyer, &context.xlm_asset, &XLM_PRICE);
    let config = client.config();

    assert_eq!(purchased, TOKENS_PER_PURCHASE);
    assert_eq!(client.balance(&context.buyer), TOKENS_PER_PURCHASE);
    assert_eq!(config.remaining_supply, TOTAL_SUPPLY - TOKENS_PER_PURCHASE);
    assert_eq!(
        xlm_client.balance(&context.admin),
        admin_xlm_before + XLM_PRICE
    );
    assert_eq!(
        xlm_client.balance(&context.buyer),
        buyer_xlm_before - XLM_PRICE
    );
}

#[test]
fn buy_renews_config_and_balance_ttl() {
    let context = setup(TOTAL_SUPPLY);
    let buyer_balance_key = DataKey::Balance(context.buyer.clone());
    let current_ledger = context.env.ledger().sequence();

    context
        .env
        .ledger()
        .set_sequence_number(current_ledger + STORAGE_TTL_BUMP - STORAGE_TTL_THRESHOLD + 5);

    let (config_ttl_before, instance_ttl_before) =
        context.env.as_contract(&context.contract_id, || {
            (
                context.env.storage().persistent().get_ttl(&DataKey::Config),
                context.env.storage().instance().get_ttl(),
            )
        });

    assert!(config_ttl_before < STORAGE_TTL_THRESHOLD);
    assert!(instance_ttl_before < STORAGE_TTL_THRESHOLD);

    let client = ContractClient::new(&context.env, &context.contract_id);
    client.buy(&context.buyer, &context.xlm_asset, &XLM_PRICE);

    let (config_ttl_after, buyer_balance_ttl_after, instance_ttl_after) =
        context.env.as_contract(&context.contract_id, || {
            (
                context.env.storage().persistent().get_ttl(&DataKey::Config),
                context
                    .env
                    .storage()
                    .persistent()
                    .get_ttl(&buyer_balance_key),
                context.env.storage().instance().get_ttl(),
            )
        });

    assert_eq!(config_ttl_after, STORAGE_TTL_BUMP);
    assert_eq!(buyer_balance_ttl_after, STORAGE_TTL_BUMP);
    assert_eq!(instance_ttl_after, STORAGE_TTL_BUMP);
}

#[test]
fn wrong_asset_is_rejected_without_state_change() {
    let context = setup(TOTAL_SUPPLY);
    let client = ContractClient::new(&context.env, &context.contract_id);
    let wrong_asset_client = TokenClient::new(&context.env, &context.wrong_asset);

    let remaining_before = client.config().remaining_supply;
    let buyer_token_before = client.balance(&context.buyer);
    let buyer_wrong_asset_before = wrong_asset_client.balance(&context.buyer);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.buy(&context.buyer, &context.wrong_asset, &XLM_PRICE)
    }));

    assert!(result.is_err());
    assert_eq!(client.config().remaining_supply, remaining_before);
    assert_eq!(client.balance(&context.buyer), buyer_token_before);
    assert_eq!(
        wrong_asset_client.balance(&context.buyer),
        buyer_wrong_asset_before
    );
}

#[test]
fn incorrect_amount_is_rejected_without_state_change() {
    let context = setup(TOTAL_SUPPLY);
    let client = ContractClient::new(&context.env, &context.contract_id);
    let xlm_client = TokenClient::new(&context.env, &context.xlm_asset);

    let remaining_before = client.config().remaining_supply;
    let buyer_token_before = client.balance(&context.buyer);
    let buyer_xlm_before = xlm_client.balance(&context.buyer);

    for incorrect_amount in [XLM_PRICE - 1, XLM_PRICE + 1] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.buy(&context.buyer, &context.xlm_asset, &incorrect_amount)
        }));

        assert!(result.is_err());
    }

    assert_eq!(client.config().remaining_supply, remaining_before);
    assert_eq!(client.balance(&context.buyer), buyer_token_before);
    assert_eq!(xlm_client.balance(&context.buyer), buyer_xlm_before);
}

#[test]
fn exhausted_supply_rejects_second_purchase_without_state_change() {
    let context = setup(TOKENS_PER_PURCHASE);
    let client = ContractClient::new(&context.env, &context.contract_id);
    let xlm_client = TokenClient::new(&context.env, &context.xlm_asset);

    client.buy(&context.buyer, &context.xlm_asset, &XLM_PRICE);

    let remaining_before = client.config().remaining_supply;
    let buyer_token_before = client.balance(&context.buyer);
    let buyer_xlm_before = xlm_client.balance(&context.buyer);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.buy(&context.buyer, &context.xlm_asset, &XLM_PRICE)
    }));

    assert!(result.is_err());
    assert_eq!(remaining_before, 0);
    assert_eq!(client.config().remaining_supply, remaining_before);
    assert_eq!(client.balance(&context.buyer), buyer_token_before);
    assert_eq!(xlm_client.balance(&context.buyer), buyer_xlm_before);
}
