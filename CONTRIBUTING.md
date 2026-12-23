# Contributing to `trialproof`

We welcome verified `trialproof-run-v1` benchmark submissions from **any** RL or post-training framework (`durer`, `verl`, `SkyRL`, `TRL`, `OpenRLHF`, `Tinker`, or custom research code).

## Submission Checklist

1. Export a canonical `trialproof-run-v1` JSON file (see [`SPEC.md`](SPEC.md)). For Durer runs:
   ```bash
   durer trialproof-export \
     --base-summary base/summary.json \
     --cand-summary cand/summary.json \
     --promotion evidence/promotion.json \
     --drift drift.json \
     --out my_run.json
   ```
2. Validate strictly (for sealed `test` splits):
   ```bash
   cargo run -- validate --strict my_run.json
   ```
3. Ingest into `runs/suite-v1/` and rebuild `docs/`:
   ```bash
   cargo run -- ingest my_run.json --dest runs/suite-v1 --strict
   cargo run -- build-site --runs runs/suite-v1 --out docs
   ```
4. Verify locally before opening a PR:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test --locked
   ```

## Data Integrity Policy

- Never edit raw numbers after export; `trialproof validate` recomputes derived axes, exact McNemar tails, paired Wald `z`, and Pinsker bounds fail-closed.
- Include a verifiable `provenance_url` pointing to public logs, receipts, or archived artifacts.
- Keep all files ASCII-clean and never add external CDNs to `docs/`.
