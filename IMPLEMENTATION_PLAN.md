# Stellar Support Token Implementation Plan

## Goal

Create a Stellar-based support mechanism for MixAI where supporters can contribute through a wallet flow and optionally receive a project support token as proof of support.

## First decision

Build on Soroban, Stellar's smart contract platform, instead of only issuing a classic Stellar asset. Soroban gives the project room to encode support rules, contribution tracking, admin controls, and future reward mechanics without redesigning the whole flow later.

## Product scope

| Area | Decision |
| --- | --- |
| Primary purpose | Let people support the project transparently on Stellar. |
| Token meaning | Proof/community support token; not ownership, equity, or profit share. |
| First network | Stellar Testnet. Mainnet only after contract tests, wallet UX, and legal wording are reviewed. |
| First payment asset | XLM, unless the product later needs USDC or another Stellar asset. |
| First UI | A minimal support page or integration in the existing MixAI web experience. |

## Open product decisions

- Token name and symbol.
- Whether the token is minted per contribution or pre-minted with a fixed supply.
- Whether supporters receive a token amount proportional to contribution size or a fixed badge-like amount.
- Whether contributions are refundable before a milestone or final immediately.
- Whether the project needs support tiers, perks, or public supporter recognition.
- Legal/compliance copy for public pages and checkout flow.

## Implementation phases

### Phase 1 — Token model and compliance framing

Define the support model before writing contract code.

Deliverables:

- Token name, symbol, decimals, and supply policy.
- Contribution rules: accepted asset, minimum amount, refund policy, and admin controls.
- Public disclaimer: support token is not an investment instrument.
- Decision on whether support events should expose supporter wallet addresses publicly in the UI.

Exit criteria:

- A maintainer can explain exactly what a supporter receives and what they do not receive.

### Phase 2 — Soroban project setup

Create the contract workspace and local development flow.

Deliverables:

- Rust/Soroban contract project under `contracts/`.
- Stellar CLI setup notes under `docs/`.
- Testnet deployment profile using environment variables only.
- Basic contract tests wired into the local workflow.

Exit criteria:

- The contract can be built and tested locally without committed secrets.

### Phase 3 — Contract MVP

Implement the smallest useful support contract.

Core contract capabilities:

- Initialize project admin and token configuration.
- Accept a support payment in the selected Stellar asset.
- Record support event data: supporter account, amount, asset, timestamp/ledger metadata.
- Mint or assign support token balance if the selected model requires it.
- Emit events for frontend indexing and transparency.
- Restrict admin-only actions.

Exit criteria:

- Tests cover initialization, successful support, invalid support, token distribution, and admin restrictions.

### Phase 4 — Testnet deployment

Deploy the MVP contract to Stellar Testnet.

Deliverables:

- Deployment script under `scripts/`.
- Testnet contract ID documented in `docs/testnet-deployment.md`.
- Manual verification checklist for contract calls.

Exit criteria:

- A test wallet can support the project on Testnet and the event/result can be verified.

### Phase 5 — Wallet and UI integration

Add a supporter-facing flow.

Recommended UX:

1. User opens the support page.
2. User connects a Stellar-compatible wallet.
3. User chooses support amount.
4. UI shows disclaimer and transaction summary.
5. User signs transaction.
6. UI confirms support and shows token/support record.

Deliverables:

- Wallet connection integration.
- Support form and transaction confirmation state.
- Error handling for rejected signatures, insufficient balance, network mismatch, and failed contract calls.

Exit criteria:

- A non-technical supporter can complete a Testnet support transaction without manual CLI steps.

### Phase 6 — Mainnet readiness

Prepare for production deployment.

Checklist:

- Contract tests pass.
- Deployment scripts are reproducible.
- Admin account custody is defined.
- Public copy avoids investment/security-token claims.
- Mainnet deployment has a rollback or disable strategy.
- Monitoring/logging plan exists for failed transactions and support events.

Exit criteria:

- Maintainer explicitly approves Mainnet launch.

## Suggested technical stack

| Layer | Tooling |
| --- | --- |
| Smart contract | Soroban + Rust |
| CLI/deployment | Stellar CLI |
| Frontend integration | Stellar JavaScript SDK and a Stellar wallet connector |
| Tests | Rust unit/integration tests for contracts; frontend tests where UI is added |
| Secrets | Environment variables and local wallet profiles only |

## Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Token is perceived as an investment | Use clear support/donation language and get legal review before Mainnet. |
| Contract funds get stuck | Keep MVP logic simple, test withdrawal/admin paths, and document emergency controls. |
| Wallet UX blocks supporters | Start with a minimal wallet flow and test with non-technical users. |
| Secrets leak into git | Use `.gitignore`, environment variables, and separate funded accounts. |
| Mainnet deployment is rushed | Require Testnet verification and maintainer approval before production. |

## Next concrete step

Answer the open product decisions, then create the Soroban contract workspace under `contracts/` and implement the contract MVP on Testnet only.
