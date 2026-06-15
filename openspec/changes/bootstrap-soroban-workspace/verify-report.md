## Verification Report

**Change**: bootstrap-soroban-workspace
**Version**: N/A
**Mode**: Standard

### Completeness
| Metric | Value |
|--------|-------|
| Tasks total | 12 |
| Tasks complete | 12 |
| Tasks incomplete | 0 |

### Build & Tests Execution
**Build**: ✅ Passed
```text
$ cargo check --workspace
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s

$ cargo fmt --all --check
(no output)
```

**Tests**: ✅ 8 passed / ❌ 0 failed / ⚠️ 0 skipped
```text
$ ./scripts/check-workspace.sh && cargo test -p starter-token
Workspace root and starter-token membership verified.
Blocking waiting for file lock on build directory
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s
Running unittests src/lib.rs (target/debug/deps/starter_token-43137bede396d795)

running 8 tests
test test::buy_renews_config_and_balance_ttl ... ok
test test::exact_price_purchase_succeeds_and_updates_balances ... ok
test test::exhausted_supply_rejects_second_purchase_without_state_change ... ok
test test::initialize_renews_config_and_instance_ttl ... ok
test test::incorrect_amount_is_rejected_without_state_change ... ok
test test::initialize_sets_supply_and_purchase_config ... ok
test test::supply_cannot_grow_after_init ... ok
test test::wrong_asset_is_rejected_without_state_change ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

$ cargo test --workspace
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
Running unittests src/lib.rs (target/debug/deps/starter_token-43137bede396d795)

running 8 tests
test test::initialize_renews_config_and_instance_ttl ... ok
test test::initialize_sets_supply_and_purchase_config ... ok
test test::supply_cannot_grow_after_init ... ok
test test::wrong_asset_is_rejected_without_state_change ... ok
test test::incorrect_amount_is_rejected_without_state_change ... ok
test test::buy_renews_config_and_balance_ttl ... ok
test test::exact_price_purchase_succeeds_and_updates_balances ... ok
test test::exhausted_supply_rejects_second_purchase_without_state_change ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
```

**Coverage**: ➖ Not available

### Spec Compliance Matrix
| Requirement | Scenario | Test | Result |
|-------------|----------|------|--------|
| Root Soroban workspace | Fresh checkout can use the root workspace | `./scripts/check-workspace.sh` + `cargo test --workspace` | ✅ COMPLIANT |
| Root Soroban workspace | Workspace files are present | Inspected `Cargo.toml`, `contracts/starter-token/Cargo.toml`, and `scripts/check-workspace.sh` | ✅ COMPLIANT |
| Starter test harness | Initial tests pass | `cargo test -p starter-token` runtime: 8/8 passing | ✅ COMPLIANT |
| Starter test harness | No secrets are required for bootstrap | `./scripts/check-workspace.sh`, `cargo test -p starter-token`, and `cargo test --workspace` ran without repo secrets | ✅ COMPLIANT |
| Fixed token supply | Initialization sets the supply | `initialize_sets_supply_and_purchase_config` | ✅ COMPLIANT |
| Fixed token supply | Supply cannot grow after init | `supply_cannot_grow_after_init` | ✅ COMPLIANT |
| XLM purchase flow | Buyer pays the exact XLM price | `exact_price_purchase_succeeds_and_updates_balances` | ✅ COMPLIANT |
| XLM purchase flow | Supply is exhausted | `exhausted_supply_rejects_second_purchase_without_state_change` | ✅ COMPLIANT |
| Invalid purchases are rejected | Wrong asset is used | `wrong_asset_is_rejected_without_state_change` | ✅ COMPLIANT |
| Invalid purchases are rejected | Incorrect payment amount is used | `incorrect_amount_is_rejected_without_state_change` | ✅ COMPLIANT |

**Compliance summary**: 10/10 scenarios compliant

### Correctness
| Check | Status | Notes |
|------|--------|-------|
| Soroban TTL renewal is implemented for bootstrap storage | ✅ Verified | `lib.rs` bumps persistent TTL for `Config` and buyer balances plus instance TTL; runtime tests `initialize_renews_config_and_instance_ttl` and `buy_renews_config_and_balance_ttl` prove renewal reaches `STORAGE_TTL_BUMP` after ledger advancement below threshold. |
| Workspace tests still pass | ✅ Verified | Both `./scripts/check-workspace.sh && cargo test -p starter-token` and `cargo test --workspace` passed. |
| `openspec/config.yaml` matches real commands | ✅ Verified | `verify.test_command` and `apply.test_command` match the documented root commands; `build_command: cargo check --workspace` also passed. |
| `.gitignore` no longer harms `Cargo.lock` reproducibility | ✅ Verified with caveat | `git check-ignore -v Cargo.lock` returned no match, so `Cargo.lock` is not ignored. In this standalone snapshot it is still untracked, so ignore rules are fixed but commit-state reproducibility is not proven here. |
| README/docs mention approval prerequisite | ✅ Verified | `README.md` and `docs/soroban-local-setup.md` both state that buyers must approve an allowance before `buy`, and explain the `transfer_from` dependency. |

### Coherence (Design)
| Decision | Followed? | Notes |
|----------|-----------|-------|
| Use `stellar contract init` scaffold as source of truth | ✅ Yes | `docs/soroban-local-setup.md` records `stellar contract init --name starter-token .` as the bootstrap origin. |
| Keep the repo root as the workspace root | ✅ Yes | Root-level workspace check and root test commands passed. |
| Use a generic starter contract name | ✅ Yes | The contract crate remains `starter-token`. |
| Store token rules in contract state | ✅ Yes | `Config` persists admin, asset, supply, price, and purchase amount fields exactly as designed. |

### Issues Found
**CRITICAL**: None

**WARNING**:
- `Cargo.lock` is no longer ignored, but the current standalone working tree still shows it as untracked in `git status --short`. That does not break this verification target, but it prevents proving committed lockfile reproducibility from this snapshot alone.

**SUGGESTION**: None

### Verdict
PASS WITH WARNINGS
The focused verification goals passed: TTL renewal has runtime coverage, workspace/root tests pass, `openspec/config.yaml` matches the actual commands, `.gitignore` no longer excludes `Cargo.lock`, and README/docs document the approval or allowance prerequisite for purchases. The only remaining caveat is that `Cargo.lock` is untracked in this standalone snapshot.
