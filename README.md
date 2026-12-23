# trialproof

**Open-Weight Model Malleability & Refinability Benchmark** — a standalone, vendor-neutral, pure-Rust validator, deterministic `TPL-1` zero-contamination DSL engine, two-tier CN/US/EU launch matrix tracker, and zero-CDN interactive leaderboard.

> Static leaderboards measure only zero-shot accuracy. **`trialproof`** treats open-weight models as *trainable materials* — pairing every **Pre-RL Base** run against its **Post-RL Refined** twin on frozen evaluation splits, tracking yield, drift, retention elasticity, Crystallization Gap, LR bandwidth, compounding fatigue, and serving throughput.

Live site (GitHub Pages): **https://david-engelmann.github.io/trialproof/**

## Six Orthogonal Axes (`suite-v1`)

| Axis | Field(s) | Formula / Meaning |
| :--- | :--- | :--- |
| 1. Latent Headroom | `pre_rl_headroom` | Pre-RL `pass@8 - pass@1` and mean token entropy on `dev` |
| 2. Plasticity / Yield | `delta_pts`, `error_reduction_ratio`, `z`, `mcnemar_p`, `e_value` | Paired gain & error reduction across RLVR (`text2sql`, `code_mbpp`) and SFT/RL (`tpl1_novel_dsl`) |
| 3. Drift Efficiency | `malleability_per_tv`, `tv_vs_base`, `kl_vs_base`, `pinsker_looseness_x` | Points gained per unit of 512-anchor total-variation drift |
| 4. Elastic Retention | `retention`, `retention_elasticity` | Unrelated held-out deltas (`gsm8k`, `code_pytest`) per `+1 pt` gained |
| 5. Crystallization Gap & Forgiveness | `crystallization_gap`, `lr_bandwidth` | `ERR(Base) - ERR(Instruct)` across same-family pairs + 3-LR survival rate |
| 6. Compounding & Speed | `compounding_curve`, `reference_model`, `cand_tokens_per_s` | Multi-round gain/TV trajectory, `schlieren` diff, and larger untrained ceiling comparison |

## Opening Two-Tier Launch Matrix (`suites/suite-v1-launch.json`)

16 Apache-2.0 / MIT checkpoints across **China, United States, and Europe** (Tier 1: `0.6B–4B`, single L4 24GB; Tier 2: `7B–9B`, single A100 40GB):

- **China (`CN`):** `Qwen3-0.6B`, `Qwen3-1.7B`, `Qwen3.5-4B` (+ `-Base`), `Qwen3-8B`, `Qwen3.5-9B` (+ `-Base`)
- **United States (`US`):** `gemma-4-E4B` (+ `-it`), `Phi-4-mini-instruct`, `SmolLM3-3B` (+ `-Base`), `Olmo-3-1025-7B`, `granite-4.2-8b`
- **Europe (`EU`):** `Ministral-3-3B-Instruct-2512`, `Ministral-3-8B-Instruct-2512`

## Quickstart

```bash
# Validate all records under runs/suite-v1/
cargo run -- validate runs/suite-v1

# View live coverage across the 16-model CN/US/EU launch matrix
cargo run -- matrix --suite suites/suite-v1-launch.json --runs runs/suite-v1

# Print the ranked leaderboard (malleability | gain | err | tv | speed | n)
cargo run -- leaderboard runs/suite-v1 --sort malleability

# Generate a deterministic zero-contamination TPL-1 DSL dataset + SHA-256 manifest
cargo run -- dsl generate --seed 42 --count 200 --out /tmp/tpl1.jsonl --manifest /tmp/tpl1_manifest.json

# Build the self-contained zero-CDN site (4 SVGs + interactive Model Picker + Matrix + Validator)
cargo run -- build-site --runs runs/suite-v1 --out docs --suite suites/suite-v1-launch.json
```

## Interop (`trialproof-run-v1`)

Wire-compatible with `durer trialproof-export` (including `durer`'s `tpl1_novel_dsl` task mirror and `durer/train/headroom.py`) as well as `verl`, `SkyRL`, `TRL`, `OpenRLHF`, and `Tinker`. See [`SPEC.md`](SPEC.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

MIT — see [`LICENSE`](LICENSE).
