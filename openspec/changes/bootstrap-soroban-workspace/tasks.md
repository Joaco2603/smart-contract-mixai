# Tasks: Bootstrap Soroban Workspace

## Review Workload Forecast

| Field | Value |
|-------|-------|
| Estimated changed lines | 500-700 |
| 400-line budget risk | High |
| Chained PRs recommended | Yes |
| Suggested split | PR 1 → PR 2 → PR 3 |
| Delivery strategy | ask-on-risk |
| Chain strategy | pending |

Decision needed before apply: Yes
Chained PRs recommended: Yes
Chain strategy: pending
400-line budget risk: High

### Suggested Work Units

| Unit | Goal | Likely PR | Notes |
|------|------|-----------|-------|
| 1 | Root Soroban scaffold | PR 1 | Workspace + ignore/docs; no product logic. |
| 2 | Starter contract rules | PR 2 | Contract state and exact XLM purchase flow. |
| 3 | Local verification | PR 3 | Tests, docs alignment, and cleanup. |

## Phase 1: Workspace Foundation

- [x] 1.1 Create root `Cargo.toml` workspace files and `contracts/starter-token/Cargo.toml` from the CLI scaffold; keep the repo root as the build/test entry point.
- [x] 1.2 Update `.gitignore` for Soroban/Cargo build artifacts and local env files only.
- [x] 1.3 Update `README.md` to reflect the real workspace root and the planned local Soroban workflow.
- [x] 1.4 Add `docs/soroban-local-setup.md` with env-only Testnet setup, no-secret rules, and maintainer notes.

## Phase 2: Contract Scaffold and Rules

- [x] 2.1 Create `contracts/starter-token/src/lib.rs` with `initialize` and `buy` APIs and state for admin, total_supply, remaining_supply, xlm_price, and tokens_per_purchase.
- [x] 2.2 Implement fixed-supply and exact-price XLM purchase checks: reject non-XLM assets, incorrect amounts, and exhausted supply without state changes.
- [x] 2.3 Wire `contracts/starter-token/src/test.rs` to the generated harness and contract entrypoints.

## Phase 3: Test-First Verification

- [x] 3.1 Add RED tests for root workspace discovery and starter crate membership from the repository root.
- [x] 3.2 Add RED/GREEN tests for init success, exact-price XLM purchase success, wrong-asset rejection, incorrect amount rejection, and supply exhaustion.
- [x] 3.3 Verify the local build/test command from `docs/soroban-local-setup.md` runs without committed secrets.

## Phase 4: Cleanup and Handoff

- [x] 4.1 Normalize any scaffold-generated names to the final generic contract name used in the design.
- [x] 4.2 Align README, docs, and test instructions with the final workspace layout.
