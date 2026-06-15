# Design: Bootstrap Soroban Workspace

This change turns the repo root into the Soroban workspace and keeps the first contract slice intentionally generic while still covering the fixed-supply XLM purchase flow from the specs. The workspace bootstrap uses the official Stellar CLI scaffold as the source of truth so later phases build on a known-good Soroban layout instead of hand-assembled files.

## Technical Approach

Generate the workspace at the repository root, then adapt the scaffold into a project-specific starter contract crate with fixed supply, exact-price XLM purchase rules, and a green Rust test harness. OpenZeppelin Stellar MCP is a reference for contract conventions only; it is not a dependency.

## Architecture Decisions

| Decision | Tradeoff | Choice |
|---|---|---|
| Bootstrap with Stellar CLI scaffold | Manual setup gives control, but higher drift risk and weaker parity with Soroban conventions. | Use `stellar contract init` as the source of truth. |
| Keep the repo root as the workspace root | Nested workspaces would complicate later phases and obscure the primary entry point. | Root-level Cargo workspace + contracts member(s). |
| Use a generic starter contract name | Sample names like `hello-world` leak template intent; domain-specific names can be too narrow too early. | Use a neutral project-specific name such as `starter-token`. |
| Store token rules in contract state | Hard-coding supply or price would block later tuning and make tests brittle. | Persist admin, total supply, remaining supply, XLM price, and purchase amount in contract state. |

## Data Flow

```text
Developer -> Stellar CLI scaffold -> root Cargo workspace
                             -> starter contract crate
                             -> generated Rust test harness

buyer -> buy() -> validate XLM payment + exact amount + supply
      -> decrement remaining_supply -> credit token balance -> emit event
```

Bootstrap flow is local-first: the workspace is created from the root, then the generated contract test path is verified immediately. Purchase flow is simple and deterministic: accept only XLM, require the exact configured price, and fail without state changes if supply is exhausted or the asset/amount is wrong.

## File Changes

| File | Action | Description |
|---|---|---|
| `Cargo.toml` | Create | Root Soroban workspace manifest. |
| `contracts/starter-token/Cargo.toml` | Create | Contract crate manifest generated from the CLI scaffold. |
| `contracts/starter-token/src/lib.rs` | Create | Fixed-supply token and XLM purchase logic. |
| `contracts/starter-token/src/test.rs` | Create | Rust tests for init, success, and failure paths. |
| `README.md` | Modify | Update repo status and point to the workspace entry point. |
| `.gitignore` | Modify | Ignore Soroban/Cargo build artifacts and local environment files. |
| `docs/soroban-local-setup.md` | Create | Env-only setup notes and Testnet-first workflow. |

## Interfaces / Contracts

```rust
pub struct Config {
    pub admin: Address,
    pub xlm_asset: Address,
    pub total_supply: i128,
    pub remaining_supply: i128,
    pub xlm_price: i128,
    pub tokens_per_purchase: i128,
}

pub fn initialize(env: Env, admin: Address, xlm_asset: Address, total_supply: i128, xlm_price: i128, tokens_per_purchase: i128)
pub fn buy(env: Env, buyer: Address, payment_asset: Address, payment_amount: i128)
```

`initialize` records the immutable supply ceiling, the accepted XLM asset, and the purchase rules. `buy` rejects non-XLM assets, rejects non-exact amounts, and rejects purchases that exceed remaining supply.

## Testing Strategy

| Layer | What to Test | Approach |
|---|---|---|
| Unit | Init, fixed-supply invariants, exact-price success/failure, wrong-asset rejection | Rust contract tests in the generated harness. |
| Integration | Root workspace discovery and crate membership | Run the generated contract test/build path from the repo root once scaffolded. |
| E2E | Manual Testnet sanity check | Deferred until a local scaffold and env-only Testnet profile exist. |

No executable runner exists today, so bootstrap verification is about proving the scaffold and test path are wired correctly first; later phases can tighten automation once the manifest and contract crate exist.

## Migration / Rollout

No migration required. This is a fresh bootstrap. Roll out as a single scaffold commit, keep secrets out of git, and keep all network-specific values externalized through local environment files.

## Open Questions

- None blocking. CLI version pinning and the final contract crate name can be finalized during implementation if needed.
