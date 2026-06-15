# soroban-workspace-bootstrap Specification

## Purpose

The repository root MUST be a Soroban workspace that provides the starter contract scaffold, local test harness, and workspace files needed for follow-on work.

## Requirements

### Requirement: Root Soroban workspace

The repository root MUST contain a Soroban workspace layout that makes the root the build/test entry point and exposes the starter contract as a workspace member.

#### Scenario: Fresh checkout can use the root workspace

- GIVEN a clean checkout with no local build artifacts
- WHEN a developer runs the standard workspace build or test command from the repository root
- THEN the workspace is discovered from the root
- AND the starter contract crate is included in the workspace.

#### Scenario: Workspace files are present

- GIVEN the repository contents
- WHEN the workspace layout is inspected
- THEN the root manifests and contract directory exist
- AND the layout is suitable for later Soroban phases.

### Requirement: Starter test harness

The workspace MUST include a starter contract with a green Rust test harness that can be executed locally.

#### Scenario: Initial tests pass

- GIVEN the generated starter contract and its test suite
- WHEN the local contract tests are run
- THEN the test harness compiles
- AND at least one contract test passes.

#### Scenario: No secrets are required for bootstrap

- GIVEN a developer without committed credentials
- WHEN they run the local bootstrap workflow
- THEN the workspace setup succeeds without requiring secrets in the repository
- AND any environment-specific values are externalized.
