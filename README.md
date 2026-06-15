# Stellar Support Token

This repository is now a root-level Soroban workspace for a starter support-token contract that accepts an exact XLM payment amount and credits a fixed token allocation.

## Current status

Bootstrap workspace ready. The first contract slice lives in `contracts/starter-token` and includes local Rust tests for initialization, exact-price purchase success, wrong-asset rejection, incorrect amount rejection, and supply exhaustion.

## Workspace entry point

Run local checks from the repository root:

```bash
./scripts/check-workspace.sh
cargo test -p starter-token
```

No committed secrets are required for those commands.

## Recommended approach

Use a Soroban smart contract for the support flow, and keep the token model intentionally simple for the first release:

- Supporters pay the configured XLM asset contract with an exact amount.
- The contract uses the Soroban token `transfer_from` flow, so buyers MUST approve the contract allowance for the configured XLM asset before calling `buy`.
- The contract transfers payment to the admin account and credits a fixed support-token balance.
- The token represents community support, not equity, ownership, revenue share, or investment return.

## Workspace shape

```text
stellar-support-token/
├── Cargo.toml
├── contracts/
│   └── starter-token/
├── docs/
├── scripts/
├── IMPLEMENTATION_PLAN.md
└── README.md
```

## Important guardrails

- Do not commit wallet secrets, private keys, seed phrases, or funded account credentials.
- Start on Stellar Testnet before Mainnet.
- Validate the legal/compliance framing before selling or promoting any token publicly.
- Avoid language that implies investment returns unless legal review explicitly allows it.

## Local setup notes

See `docs/soroban-local-setup.md` for the bootstrap workflow, prerequisites, and no-secret policy.

## Purchase flow reminder

Before a purchase succeeds on Testnet or in any live Soroban environment, the buyer account MUST submit a token approval for the XLM asset contract that authorizes `starter-token` to spend at least the exact purchase amount. The local Rust tests mock auth for convenience, but real `buy` calls depend on that approval because the contract collects payment with `transfer_from`.
