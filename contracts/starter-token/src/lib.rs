#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
};

#[contract]
pub struct Contract;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    InvalidConfig = 2,
    WrongAsset = 3,
    IncorrectAmount = 4,
    SupplyExhausted = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub admin: Address,
    pub xlm_asset: Address,
    pub total_supply: i128,
    pub remaining_supply: i128,
    pub xlm_price: i128,
    pub tokens_per_purchase: i128,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Config,
    Balance(Address),
}

const STORAGE_TTL_THRESHOLD: u32 = 172_800;
const STORAGE_TTL_BUMP: u32 = 5_184_000;

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PurchaseEvent {
    #[topic]
    pub buyer: Address,
    pub payment_amount: i128,
    pub tokens_purchased: i128,
    pub remaining_supply: i128,
}

#[contractimpl]
impl Contract {
    pub fn initialize(
        env: Env,
        admin: Address,
        xlm_asset: Address,
        total_supply: i128,
        xlm_price: i128,
        tokens_per_purchase: i128,
    ) {
        admin.require_auth();

        if env.storage().persistent().has(&DataKey::Config) {
            env.panic_with_error(ContractError::AlreadyInitialized);
        }

        if total_supply <= 0
            || xlm_price <= 0
            || tokens_per_purchase <= 0
            || tokens_per_purchase > total_supply
        {
            env.panic_with_error(ContractError::InvalidConfig);
        }

        let config = Config {
            admin,
            xlm_asset,
            total_supply,
            remaining_supply: total_supply,
            xlm_price,
            tokens_per_purchase,
        };

        Self::set_config(&env, &config);
        Self::extend_instance_ttl(&env);
    }

    pub fn buy(env: Env, buyer: Address, payment_asset: Address, payment_amount: i128) -> i128 {
        buyer.require_auth();

        let mut config = Self::config(env.clone());

        if payment_asset != config.xlm_asset {
            env.panic_with_error(ContractError::WrongAsset);
        }

        if payment_amount != config.xlm_price {
            env.panic_with_error(ContractError::IncorrectAmount);
        }

        if config.remaining_supply < config.tokens_per_purchase {
            env.panic_with_error(ContractError::SupplyExhausted);
        }

        let contract_address = env.current_contract_address();
        token::TokenClient::new(&env, &payment_asset).transfer_from(
            &contract_address,
            &buyer,
            &config.admin,
            &payment_amount,
        );

        config.remaining_supply -= config.tokens_per_purchase;
        Self::set_config(&env, &config);

        let balance_key = DataKey::Balance(buyer.clone());
        let updated_balance = Self::read_balance(&env, &balance_key) + config.tokens_per_purchase;
        Self::set_balance(&env, &balance_key, updated_balance);
        Self::extend_instance_ttl(&env);

        PurchaseEvent {
            buyer,
            payment_amount,
            tokens_purchased: config.tokens_per_purchase,
            remaining_supply: config.remaining_supply,
        }
        .publish(&env);

        config.tokens_per_purchase
    }

    pub fn balance(env: Env, account: Address) -> i128 {
        let balance_key = DataKey::Balance(account);
        let balance = Self::read_balance(&env, &balance_key);

        if env.storage().persistent().has(&balance_key) {
            Self::extend_persistent_ttl(&env, &balance_key);
        }

        balance
    }

    pub fn config(env: Env) -> Config {
        let config = env
            .storage()
            .persistent()
            .get(&DataKey::Config)
            .unwrap_or_else(|| env.panic_with_error(ContractError::InvalidConfig));

        Self::extend_persistent_ttl(&env, &DataKey::Config);
        Self::extend_instance_ttl(&env);

        config
    }

    fn set_config(env: &Env, config: &Config) {
        env.storage().persistent().set(&DataKey::Config, config);
        Self::extend_persistent_ttl(env, &DataKey::Config);
    }

    fn set_balance(env: &Env, balance_key: &DataKey, balance: i128) {
        env.storage().persistent().set(balance_key, &balance);
        Self::extend_persistent_ttl(env, balance_key);
    }

    fn read_balance(env: &Env, balance_key: &DataKey) -> i128 {
        env.storage().persistent().get(balance_key).unwrap_or(0)
    }

    fn extend_persistent_ttl(env: &Env, key: &DataKey) {
        env.storage()
            .persistent()
            .extend_ttl(key, STORAGE_TTL_THRESHOLD, STORAGE_TTL_BUMP);
    }

    fn extend_instance_ttl(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(STORAGE_TTL_THRESHOLD, STORAGE_TTL_BUMP);
    }
}

mod test;
