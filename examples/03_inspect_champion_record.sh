#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:${PATH}"

CHAMPION="runs/suite-v1/qwen3-8b-klguard-v2_tpl1_novel_dsl_v2_open-v1.json"

cd "${REPO_ROOT}"

echo "=== Strict Validation: Qwen/Qwen3-8B strict tpl1-v2 champion ==="
cargo run --quiet -- validate --strict "${CHAMPION}"

echo ""
echo "=== Champion Record JSON ==="
cat "${CHAMPION}"
