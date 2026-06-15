# fixed-supply-xlm-purchase Specification

## Purpose

The starter contract MUST model a fixed-supply token that can be purchased with XLM using a simple, testable exchange flow.

## Requirements

### Requirement: Fixed token supply

The contract MUST initialize with a fixed total token supply and MUST NOT increase total supply after initialization.

#### Scenario: Initialization sets the supply

- GIVEN a valid initialization request
- WHEN the contract is created
- THEN the configured total supply is recorded
- AND the supply is available for later purchase or distribution.

#### Scenario: Supply cannot grow after init

- GIVEN an initialized contract
- WHEN a caller attempts to increase the total token supply
- THEN the operation fails
- AND the recorded total supply remains unchanged.

### Requirement: XLM purchase flow

The contract MUST allow a buyer to purchase the starter token by paying the configured XLM price and receiving the configured token amount.

#### Scenario: Buyer pays the exact XLM price

- GIVEN an initialized contract with remaining token supply
- WHEN a buyer sends the exact configured XLM payment
- THEN the buyer receives the configured token amount
- AND the remaining supply decreases accordingly.

#### Scenario: Supply is exhausted

- GIVEN an initialized contract with insufficient remaining supply
- WHEN a buyer attempts the purchase
- THEN the transaction fails
- AND no token balance or supply state changes occur.

### Requirement: Invalid purchases are rejected

The contract MUST reject purchase attempts that do not match the configured XLM purchase rules.

#### Scenario: Wrong asset is used

- GIVEN an initialized contract
- WHEN a buyer attempts to purchase with a non-XLM asset
- THEN the transaction fails
- AND the contract state is unchanged.

#### Scenario: Incorrect payment amount is used

- GIVEN an initialized contract
- WHEN a buyer sends less or more than the configured XLM price
- THEN the transaction fails
- AND the buyer receives no token allocation.
