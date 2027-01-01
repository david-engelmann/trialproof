#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:${PATH}"

EXPECTED_SHA="87b6f4ea5c7c6d9d712f11fd96e5b22bc79171cbc77d54509c203cffcf16c255"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

cd "${REPO_ROOT}"

echo "=== Generating deterministic tpl1-v2 dataset (seed=3003, count=500) ==="
cargo run --quiet -- dsl generate \
  --seed 3003 \
  --count 500 \
  --version v2 \
  --out "${TMP_DIR}/tpl1_v2_3003.jsonl" \
  --manifest "${TMP_DIR}/tpl1_v2_3003_manifest.json"

ACTUAL_SHA="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["manifest_sha256"])' "${TMP_DIR}/tpl1_v2_3003_manifest.json")"

echo "Expected SHA-256: ${EXPECTED_SHA}"
echo "Actual   SHA-256: ${ACTUAL_SHA}"

if [[ "${ACTUAL_SHA}" != "${EXPECTED_SHA}" ]]; then
  echo "ERROR: tpl1-v2 manifest SHA-256 mismatch!" >&2
  exit 1
fi

echo "OK: bit-exact tpl1-v2 manifest verified (500 branch-and-boundary-covering examples)."
