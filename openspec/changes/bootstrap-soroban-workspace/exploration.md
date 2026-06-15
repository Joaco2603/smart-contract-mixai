## Exploration: bootstrap-soroban-workspace

### Current State
The repository is planning-only today. `README.md` explicitly says no contract has been generated or deployed, `IMPLEMENTATION_PLAN.md` defines Soroban setup as Phase 2, and the repo contains no `Cargo.toml`, Rust source, contract folders, or executable tests. `openspec/config.yaml` also confirms no test runner, build manifest, or local workflow exists yet.

### Affected Areas
- `README.md` — documents the repo as planning-only and suggests the future `contracts/`, `scripts/`, `docs/`, and `tests/` layout.
- `IMPLEMENTATION_PLAN.md` — defines the intended Phase 2 deliverables: Soroban workspace, setup notes, env-based Testnet profile, and basic contract tests.
- `openspec/config.yaml` — records that strict TDD is currently disabled because no executable test harness exists.
- `openspec/changes/bootstrap-soroban-workspace/exploration.md` — captures the exploration needed before proposal/spec/design work.

### Approaches
1. **CLI scaffold first** — Use the official Stellar CLI scaffold as the first implementation slice, targeting this repo as the Soroban workspace root and generating a single starter contract with its default Rust test harness.
   - Pros: Matches Stellar documentation, creates the Cargo workspace plus `contracts/` structure automatically, includes a known-good sample contract and test, and minimizes bootstrap mistakes.
   - Cons: Produces template code that will later need to be renamed/adapted from sample behavior to support-token behavior.
   - Effort: Low

2. **Manual Rust workspace first** — Create `Cargo.toml`, `contracts/`, contract crate files, and test harness manually without using the Stellar CLI initializer.
   - Pros: Full control over naming, file layout, and initial dependencies from day one.
   - Cons: Higher risk of drifting from Soroban workspace conventions, easy to miss generated test/client patterns, and more setup work before the repo can prove local build/test success.
   - Effort: Medium

### Recommendation
Use **CLI scaffold first** as the minimal safe first slice. The first implementation slice should be: bootstrap the repo into a real Soroban Cargo workspace using `stellar contract init` with a project-specific contract name, preserve the repo root as the workspace root, and stop after executable build/test wiring is proven locally. That slice is small, reversible, aligned with official Soroban conventions, and gives SDD/TDD a real harness to build on before any product logic is introduced.

Concretely, the slice should aim to add only the workspace scaffold, starter contract crate, and the default Rust test path needed to run local contract tests. Product behavior for support payments, tokenomics, admin rules, or deployment scripts should remain out of scope for this slice.

### Risks
- Initializing with the default `hello-world` naming may leak sample-oriented names into later phases; the scaffold should use a project-relevant contract name from the start.
- If the scaffold is generated in the wrong directory shape, later docs/scripts may need churn; the repo root should remain the workspace root so the planned `contracts/`, `docs/`, and `scripts/` layout still fits.
- TDD cannot be enforced until the scaffold exists; the proposal/spec should explicitly treat workspace bootstrap as the prerequisite slice that enables later strict test-first work.

### Ready for Proposal
Yes — propose a first slice that scaffolds the official Soroban workspace and proves `cargo test` (or the equivalent generated Rust test command) runs locally, without adding support-token product logic yet.
