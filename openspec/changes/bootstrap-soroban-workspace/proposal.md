# Proposal: Bootstrap Soroban Workspace

## Intent

Turn the repo root into a real Soroban workspace so later phases build on a generated CLI scaffold, executable tests, and a stable contract layout instead of hand-assembled setup.

## Scope

### In Scope
- Initialize the repo root as the Soroban workspace with the Stellar CLI scaffold.
- Add base config, workspace manifests, and a starter contract with a green Rust test harness.
- Include a simple fixed-supply token flow with XLM purchase logic in the first slice.

### Out of Scope
- Mainnet deployment, UI work, governance, upgradeability, and complex tokenomics.
- Nonessential refactors beyond what the scaffold requires.

## Capabilities

### New Capabilities
- `soroban-workspace-bootstrap`: repo-root workspace initialization, base config, and test harness.
- `fixed-supply-xlm-purchase`: generic starter token behavior with XLM purchase logic and tests.

### Modified Capabilities
- None.

## Approach

Use `stellar contract init` as the source of truth for workspace scaffolding, then adapt the generated contract into a generic starter token. Keep the repo root as the workspace root and validate the generated test path immediately. Treat OpenZeppelin Stellar MCP as a reference for contract conventions, but keep the first slice minimal and generic.

## Affected Areas

| Area | Impact | Description |
|------|--------|-------------|
| `Cargo.toml` / workspace files | New | Root Soroban workspace bootstrap |
| `contracts/` | New | Starter contract scaffold and tests |
| `scripts/` / support docs | New | Minimal local workflow and setup notes |
| `openspec/changes/bootstrap-soroban-workspace/proposal.md` | New | Proposal definition |

## Risks

| Risk | Likelihood | Mitigation |
|------|------------|------------|
| Generated scaffold names leak into later phases | Medium | Start with a generic contract name and normalize naming early. |
| Workspace shape drifts from expected repo layout | Medium | Keep the repo root as the workspace root and avoid manual assembly. |
| First slice grows beyond bootstrap scope | Medium | Keep only scaffold, harness, base config, and the minimal XLM purchase path. |

## Rollback Plan

Remove the generated Soroban workspace files, restore the pre-scaffold repository state, and revert this change folder if the scaffold or test harness proves unstable.

## Dependencies

- Stellar CLI with Soroban support installed locally.
- Testnet-oriented environment assumptions; no Mainnet dependency.

## Success Criteria

- [ ] The repo root is a working Soroban workspace.
- [ ] The starter contract test harness runs green locally.
- [ ] The first slice includes fixed-supply XLM purchase logic covered by tests.
- [ ] Later proposal/spec phases can build on the scaffold without reworking the workspace root.
