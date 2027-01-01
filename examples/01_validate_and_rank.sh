#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:${PATH}"

cd "${REPO_ROOT}"

echo "=== 1. Repository Doctor (41 records, 8 byte-exact site files, 0 CDNs) ==="
cargo run --quiet -- doctor

echo ""
echo "=== 2. Launch Matrix (23-model CN/US/EU coverage) ==="
cargo run --quiet -- matrix --suite suites/suite-v1-launch.json --runs runs/suite-v1

echo ""
echo "=== 3. Ranked Leaderboard (sorted by malleability = delta_pts / TV) ==="
cargo run --quiet -- leaderboard runs/suite-v1 --sort malleability
