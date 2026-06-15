## Soroban Local Setup

### Purpose

This repository is a Soroban workspace rooted at the repository root. The first contract is `starter-token`.

### Prerequisites

- Stellar CLI with Soroban support (`stellar --version`)
- Rust and Cargo

### No-secret policy

- Local bootstrap checks do not require committed secrets.
- Keep funded account credentials, seed phrases, PEM files, and network-specific values outside git.
- Use local environment files only when you move beyond local tests or into Testnet deployment work.

### Root-level verification

Run these commands from the repository root:

```bash
./scripts/check-workspace.sh
cargo test -p starter-token
```

The workspace check proves Cargo discovers the workspace from the root and includes `starter-token` as a workspace member.

### Maintainer notes

- The workspace scaffold came from `stellar contract init --name starter-token .`.
- The purchase flow uses a configured XLM asset contract address for deterministic local tests.
- Real purchases require a prior token approval/allowance for the XLM asset contract because `buy` collects payment with `transfer_from`; a buyer must approve `starter-token` to spend at least the exact `xlm_price` before calling `buy`.
- Treat OpenZeppelin Stellar guidance as an architectural reference only; do not add it as a runtime dependency in this bootstrap slice.
