#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
metadata_file="$(mktemp)"
trap 'rm -f "$metadata_file"' EXIT

cargo metadata --format-version 1 --no-deps --manifest-path "$repo_root/Cargo.toml" > "$metadata_file"

python3 - "$metadata_file" "$repo_root" <<'PY'
import json
import pathlib
import sys

metadata_path = pathlib.Path(sys.argv[1])
repo_root = pathlib.Path(sys.argv[2]).resolve()
data = json.loads(metadata_path.read_text())

workspace_root = pathlib.Path(data["workspace_root"]).resolve()
if workspace_root != repo_root:
    raise SystemExit(f"workspace root mismatch: expected {repo_root}, got {workspace_root}")

packages = {
    pkg["name"]: pathlib.Path(pkg["manifest_path"]).resolve()
    for pkg in data["packages"]
}
expected_manifest = (repo_root / "contracts" / "starter-token" / "Cargo.toml").resolve()

if packages.get("starter-token") != expected_manifest:
    raise SystemExit(
        f"starter-token workspace member missing or incorrect: {packages.get('starter-token')}"
    )

print("Workspace root and starter-token membership verified.")
PY
