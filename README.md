# trialproof

[![CI](https://github.com/david-engelmann/trialproof/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/trialproof/actions/workflows/ci.yml)
[![Build Leaderboard Site](https://github.com/david-engelmann/trialproof/actions/workflows/pages.yml/badge.svg)](https://github.com/david-engelmann/trialproof/actions/workflows/pages.yml)
[![Live Leaderboard](https://img.shields.io/badge/leaderboard-trialproof.dev-1d4ed8)](https://trialproof.dev/)
[![License: MIT](https://img.shields.io/badge/license-MIT-2dd4bf)](LICENSE)

**Open-Weight Model Malleability & Refinability Benchmark** — a standalone, vendor-neutral, pure-Rust validator, deterministic `TPL-1` zero-contamination DSL engine, three-tier CN/US/EU 23-model launch matrix tracker, and zero-CDN interactive leaderboard.

> Static leaderboards measure only zero-shot accuracy. **`trialproof`** treats open-weight models as *trainable materials* — pairing every **Pre-RL Base** run against its **Post-RL Refined** twin on frozen evaluation splits, tracking yield, drift, retention elasticity, Crystallization Gap, LR bandwidth, compounding fatigue, and serving throughput.

Live site: **https://trialproof.dev/**

<p align="center">
  <a href="https://trialproof.dev/">
    <img src="docs/assets/malleability-frontier.svg" alt="trialproof Malleability Frontier plotting accuracy gain (delta_pts) against measured TV drift (256 anchors for TPL-1 runs, 512 anchors for SQL runs)" width="100%"/>
  </a>
</p>

<p align="center">
  <a href="https://trialproof.dev/">
    <img src="docs/assets/scaling-curve.svg" alt="trialproof Scaling Curve plotting parameter count vs Error Reduction Ratio on tpl1_novel_dsl" width="100%"/>
  </a>
</p>

<p align="center">
  <a href="https://trialproof.dev/">
    <img src="docs/assets/region-matrix.svg" alt="trialproof Three-Tier CN US EU Launch Matrix across 23 Apache-2.0 and MIT checkpoints" width="100%"/>
  </a>
</p>

## Live Verified Highlights (`runs/suite-v1`, 40 runs, 2 Pareto Frontier, 7 Crystallization Gaps — `23/23` `standard-v1` + `8/8` `open-v1` Complete)

| Model | Region | Task (`split`, `n`) | Base → Cand | Gain (pts) | ERR | TV Drift | Malleability (`Δ/TV`) | Grade |
| :--- | :---: | :--- | :---: | ---: | ---: | ---: | ---: | :---: |
| **`Qwen/Qwen3-8B`** | `CN` | **`tpl1_novel_dsl`** (`SDPO`, `500`) | `23.00% → 100.00%` | **`+77.00`** | **`100.0%`** | **`0.0370`** | **`2079.8*`** (`385/0`, `z=40.87`, KL veto) | **`A+`** |
| **`google/gemma-4-12B-it`** | `US` | **`tpl1_novel_dsl`** (`SDPO`, `500`) | `48.40% → 100.00%` | **`+51.60`** | **`100.0%`** | **`0.0356`** | **`1448.9*`** (`258/0`, `z=23.06`, KL veto) | **`A+`** |
| **`mistralai/Ministral-3-8B-Instruct-2512`** | `EU` | **`tpl1_novel_dsl`** (`SDPO`, `500`) | `0.00% → 100.00%` | **`+100.00`** | **`100.0%`** | `0.0714` | **`1399.8*`** (`500/0`, `z=22.36`, TV veto) | **`A+`** |
| **`Qwen/Qwen3.5-4B-Base`** | `CN` | `tpl1_novel_dsl` (`SDPO`, `500`) | `0.00% → 100.00%` | **`+100.00`** | **`100.0%`** | `0.0819` | `1221.3` (`500/0`, `z=22.36`, TV veto) | **`A+`** |
| **`Qwen/Qwen3.5-4B`** | `CN` | `tpl1_novel_dsl` (`SDPO`, `500`) | `7.80% → 100.00%` | `+92.20` | `100.0%` | `0.0824` | `1119.0` (`461/0`, `z=76.80`, TV veto) | `A+` |
| **`swiss-ai/Apertus-8B-Instruct-2509`** | `EU` | `tpl1_novel_dsl` (`SDPO`, `500`) | `52.60% → 88.00%` | `+35.40` | `74.7%` | **`0.0390`** | **`907.6`** (`177/0`, `z=16.54`, `promote`) | **`A+`** |
| **`microsoft/Phi-4-mini-instruct`** | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `3.60% → 52.40%` | `+48.80` | `50.6%` | `0.0550` | `886.6` (`244/0`, `z=21.81`, `promote`) | `A+` |
| **`google/gemma-4-12B`** | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `4.80% → 100.00%` | **`+95.20`** | **`100.0%`** | `0.1087` | `875.7` (`476/0`, `z=99.48`, KL veto) | **`A+`** |
| `Qwen/Qwen3-1.7B` | `CN` | `tpl1_novel_dsl` (`CISPO`, `500`) | `10.80% → 52.40%` | `+41.60` | `46.6%` | `0.0479` | `868.5` (`208/0`, `z=18.85`, `promote`) | `A+` |
| `google/gemma-4-E4B-it` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `52.40% → 100.00%` | `+47.60` | `100.0%` | `0.0548` | `867.9` (`238/0`, `z=21.29`, KL veto, `-95.5%` gap) | `A+` |
| `Qwen/Qwen3-1.7B` | `CN` | `tpl1_novel_dsl` (`R2 SDPO`, `500`) | `10.80% → 52.40%` | `+41.60` | `46.6%` | `0.0527` | `788.7` (KL gate rejected) | `A+` |
| `Qwen/Qwen3-1.7B` | `CN` | `tpl1_novel_dsl` (`SFT`, `500`) | `10.80% → 100.00%` | `+89.20` | `100.0%` | `0.1329` | `671.0` (`446/0`, `z=64.20`, RLVR KL veto) | `A+` |
| `Qwen/Qwen3-1.7B` | `CN` | `tpl1_novel_dsl` (`SFT+SDPO`, `500`) | `10.80% → 100.00%` | `+89.20` | `100.0%` | `0.1360` | `655.8` (TV early stop, RLVR KL veto) | `A+` |
| `HuggingFaceTB/SmolLM3-3B-Base` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `8.20% → 42.80%` | `+34.60` | `37.7%` | `0.0764` | `453.1` (`173/0`, `z=16.25`, TV veto) | `A+` |
| `Qwen/Qwen3-1.7B` | `CN` | `tpl1_novel_dsl` (`SDPO`, `500`) | `10.80% → 29.60%` | `+18.80` | `21.1%` | `0.0479` | `392.5` (`127/33`, `z=7.87`, `promote`) | `A+` |
| `Qwen/Qwen3.5-9B` | `CN` | `tpl1_novel_dsl` (`SDPO`, `500`) | `75.20% → 100.00%` | `+24.80` | `100.0%` | `0.0838` | `295.9` (`124/0`, `z=12.83`, KL veto) | `A+` |
| `Qwen/Qwen3-0.6B` | `CN` | `text2sql_heldout` (`test`, `1,750`) | `43.03% → 53.49%` | `+10.46` | `18.4%` | `0.0450` | `232.6` | `C` |
| `Qwen/Qwen3-0.6B` | `CN` | `text2sql_heldout` (`3-round dev`, `2,000`) | `43.20% → 57.95%` | `+14.75` | `26.0%` | `0.0743` | `198.5` | `A+` |
| `Qwen/Qwen3.5-9B-Base` | `CN` | `tpl1_novel_dsl` (`SDPO`, `500`) | `86.00% → 100.00%` | `+14.00` | `100.0%` | `0.0755` | `185.4` (`70/0`, `z=9.01`, TV veto) | `A+` |
| `Qwen/Qwen3-1.7B` | `CN` | `text2sql_heldout` (`SDPO R3 test`, `1,750`) | `59.89% → 64.63%` | `+4.74` | `11.8%` | `0.0418` | `113.6` (`158/75`, `z=5.48`) | `A` |
| `Qwen/Qwen3-1.7B` | `CN` | `text2sql_final_exam` (`test`, `2,330`) | `59.14% → 64.55%` | `+5.41` | `13.2%` | `0.0483` | `111.9` (`242/116`, `z=6.72`) | `A` |
| `Qwen/Qwen3-1.7B` | `CN` | `text2sql_heldout` (`dev`, `2,000`) | `60.75% → 65.15%` | `+4.40` | `11.2%` | `0.0456` | `96.5` | `B` |
| `ibm-granite/granite-4.2-8b` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `93.80% → 100.00%` | `+6.20` | `100.0%` | `0.0736` | `84.2` (`31/0`, `z=5.74`, KL veto) | `B` |
| `google/gemma-4-E4B` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `3.20% → 7.60%` | `+4.40` | `4.5%` | `0.0863` | `51.0` (`34/12`, `z=3.28`, TV veto) | `C` |
| `swiss-ai/Apertus-8B-2509` | `EU` | `tpl1_novel_dsl` (`SDPO`, `500`) | `0.00% → 0.00%` | `+0.00` | `0.0%` | `0.0567` | `0.0` (`-74.7%` gap vs Instruct) | `D` |
| `openai/gpt-oss-20b` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`)† | `0.00% → 0.00%` | `+0.00` | `0.0%` | `0.0433` | `0.0` (`61.63 tok/s`, Tier 3) | `D` |
| `thinkingmachines/Inkling-2-Mini-Base` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`)† | `0.00% → 0.00%` | `+0.00` | `0.0%` | `0.0206` | `0.0` (`10.88 tok/s`, Tier 3) | `D` |
| `thinkingmachines/Inkling-2-Mini` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`)† | `0.00% → 0.00%` | `+0.00` | `0.0%` | `0.0324` | `0.0` (`18.77 tok/s`, Tier 3) | `D` |
| `Qwen/Qwen3-0.6B` | `CN` | `tpl1_novel_dsl` (`SDPO`, `500`) | `0.00% → 0.00%` | `+0.00` | `0.0%` | `0.0671` | `0.0` | `D` |
| `HuggingFaceTB/SmolLM3-3B` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `0.00% → 0.00%` | `+0.00` | `0.0%` | `0.0739` | `0.0` (`+37.7%` gap vs Base) | `D` |
| `allenai/Olmo-3-1025-7B` | `US` | `tpl1_novel_dsl` (`SDPO`, `500`) | `12.60% → 0.00%` | `-12.60` | `-14.4%` | `0.0634` | `-198.9` (`0/63`, rejected) | `D` |
| `mistralai/Ministral-3-3B-Instruct-2512` | `EU` | `tpl1_novel_dsl` (`SDPO`, `500`) | `23.80% → 4.00%` | `-19.80` | `-26.0%` | `0.0954` | `-207.5` (`0/99`, rejected) | `D` |

*\* Pareto frontier compares accuracy gain (`delta_pts`) against measured TV drift (`tv_vs_base`, matching `src/compare.rs`). Note that `ministral-3-8b-instruct-2512_tpl1_novel_dsl_standard-v1` lies on the raw `(TV, delta_pts)` envelope but is TV-vetoed (`TV 0.0714 > 0.068`, `promote: false`) and excluded from certified champions. Eight of the 23 `standard-v1` runs stay within both KL and TV caps; three of those eight also show statistically significant gain (`promote: true`): `microsoft/Phi-4-mini-instruct`, `Qwen/Qwen3-1.7B`, and `swiss-ai/Apertus-8B-Instruct-2509`. The 6 runs marked `TV veto` have `tv_vs_base > 0.068` (`durer#23`). † On `standard-v1`, `openai/gpt-oss-20b` (`0.0% → 0.0%`) and `thinkingmachines/Inkling-2-Mini` (`-Base` and instruct) reflect pre-Harmony `tpl1-v1` runs; `openai/gpt-oss-20b`'s `open-v1` run (`4.2% → 53.4%`, `promote: true`) used the Harmony `tpl1-strict-v2` parser. On `suite-v1` `tpl1_novel_dsl`, a score reflects whether an answer **passes all 5 test cases** (not full semantic equivalence); `tpl1-v2` adds 9–10 branch- and boundary-covering test cases per question via `cargo run -- dsl generate --version v2`.*

### `open-v1` Targeted Ablations (`8/8` Complete — 6 New Certified `promote: true` Champions)

| Model | Region | Arm (`SDPO`, `n=500`) | Base → Cand | Gain (pts) | ERR | TV / KL | Malleability (`Δ/TV`) | Gate Verdict |
| :--- | :---: | :--- | :---: | ---: | ---: | :---: | ---: | :---: |
| **`Qwen/Qwen3-8B`** | `CN` | Arm 1 (`klguard`, `best_in_budget`)‡ | `22.60% → 99.80%` | **`+77.20`** | **`99.7%`** | **`0.0322`** / **`0.2904`** | **`2398.2`** (`386/0`, `z=41.10`) | **`promote`** |
| **`google/gemma-4-12B-it`** | `US` | Arm 1 (`klguard`, `best_in_budget`) | `49.60% → 100.00%` | **`+50.40`** | **`100.0%`** | **`0.0344`** / **`0.3472`** | **`1465.8`** (`252/0`, `z=22.52`) | **`promote`** |
| **`google/gemma-4-12B`** | `US` | Arm 1 (`klguard`, `best_in_budget`)§ | `24.80% → 99.40%` | **`+74.60`** | **`99.2%`** | **`0.0526`** / **`0.1424`** | **`1417.2`** (`374/1`, `z=37.88`) | **`promote`** |
| **`google/gemma-4-E4B-it`** | `US` | Arm 1 (`klguard`, `best_in_budget`) | `52.40% → 100.00%` | **`+47.60`** | **`100.0%`** | **`0.0405`** / **`0.3602`** | **`1175.3`** (`238/0`, `z=21.29`) | **`promote`** |
| **`openai/gpt-oss-20b`** | `US` | Arm 3 (Harmony `lr=4e-4`, `mxfp4`)‖ | `4.20% → 53.40%` | **`+49.20`** | **`51.4%`** | **`0.0626`** / **`0.0497`** | **`786.4`** (`250/4`, `z=21.31`) | **`promote`** |
| **`mistralai/Ministral-3-3B-Instruct-2512`** | `EU` | Arm 2 (`lr=2e-5`) | `23.80% → 52.40%` | **`+28.60`** | **`37.5%`** | **`0.0552`** / **`0.0772`** | **`517.9`** (`143/0`, `z=14.14`) | **`promote`** |
| `thinkingmachines/Inkling-2-Mini-Base` | `US` | Arm 3 (`lr=4e-4`, `modelopt`) | `0.00% → 0.00%` | `0.00` | `0.0%` | `0.0396` / `0.0559` | `0.0` (`0/0`, `z=0.00`) | plateau |
| `allenai/Olmo-3-1025-7B` | `US` | Arm 2 (`lr=2e-5`) | `12.80% → 0.20%` | `-12.60` | `-14.4%` | `0.0156` / `0.0061` | `-807.9` (`0/63`, `z=-8.48`) | rejected |

*‡ `qwen3-8b-klguard` completed on the earlier pre-`3693d6b` L4 pass (`TV = 0.0322 <= 0.068` and `KL = 0.2904 <= 0.4303` both pass). § `gemma-4-12b-klguard` records `truncated_frac = 0.974`. ‖ `gpt-oss-20b-harmony-lr4e4` records `truncated_frac = 0.464`. All 8/8 `open-v1` runs complete.*

## Six Orthogonal Axes (`suite-v1`)

| Axis | Field(s) | Formula / Meaning |
| :--- | :--- | :--- |
| 1. Latent Headroom | `pre_rl_headroom` | Pre-RL `pass@8 - pass@1` and mean token entropy on `dev` |
| 2. Plasticity / Yield | `delta_pts`, `error_reduction_ratio`, `z`, `mcnemar_p`, `e_value` | Paired gain & error reduction across RLVR (`text2sql`, `code_mbpp`) and SFT/RL (`tpl1_novel_dsl`) |
| 3. Drift Efficiency | `malleability_per_tv`, `tv_vs_base`, `kl_vs_base`, `pinsker_looseness_x` | Points gained per unit of total-variation drift (256 anchors for TPL-1 runs, 35 of 40; 512 anchors for SQL runs, 5 of 40) |
| 4. Elastic Retention | `retention`, `retention_elasticity` | Unrelated held-out deltas (`gsm8k`, `code_pytest`) per `+1 pt` gained |
| 5. Crystallization Gap & Forgiveness | `crystallization_gap`, `lr_bandwidth` | `ERR(Base) - ERR(Instruct)` across same-family pairs + 3-LR survival rate |
| 6. Compounding & Speed | `compounding_curve`, `reference_model`, `cand_tokens_per_s` | Multi-round gain/TV trajectory, `schlieren` diff, and larger untrained ceiling comparison |

## Opening Three-Tier Launch Matrix (`suites/suite-v1-launch.json`, 23 Models)

23 Apache-2.0 / MIT checkpoints across **China, United States, and Europe** (Tier 1: `0.6B–4B`, single L4 24GB; Tier 2: `7B–12B`, single A100 40GB; Tier 3: `20B–26B`, single A100 80GB):

- **China (`CN`):** `Qwen3-0.6B`, `Qwen3-1.7B`, `Qwen3.5-4B` (+ `-Base`), `Qwen3-8B`, `Qwen3.5-9B` (+ `-Base`)
- **United States (`US`):** `gemma-4-E4B` (+ `-it`), `Phi-4-mini-instruct`, `SmolLM3-3B` (+ `-Base`), `Olmo-3-1025-7B`, `granite-4.2-8b`, `gemma-4-12B` (+ `-it`), **`Inkling-2-Mini`** (+ `-Base`, `26.4B`), **`gpt-oss-20b`** (`20.9B`)
- **Europe (`EU`):** `Ministral-3-3B-Instruct-2512`, `Ministral-3-8B-Instruct-2512`, **`Apertus-8B-2509`** (+ `-Instruct-2509`)

## Quickstart

```bash
# Validate all records, verify docs/ matches a fresh build byte-for-byte, and scan zero-CDN
cargo run -- doctor

# View live coverage across the 23-model CN/US/EU launch matrix
cargo run -- matrix --suite suites/suite-v1-launch.json --runs runs/suite-v1

# Print the ranked leaderboard (malleability | gain | err | tv | speed | n)
cargo run -- leaderboard runs/suite-v1 --sort malleability

# Generate a deterministic zero-contamination TPL-1 dataset + SHA-256 manifest
# (suite-v1 uses 5 random test cases/item; use --version v2 for 9-10 branch/boundary tests/item)
cargo run -- dsl generate --seed 42 --count 200 --version v1 --out /tmp/tpl1.jsonl --manifest /tmp/tpl1_manifest.json
cargo run -- dsl generate --seed 3003 --count 500 --version v2 --out /tmp/tpl1_v2.jsonl --manifest /tmp/tpl1_v2_manifest.json

# Build the self-contained zero-CDN site (6 SVGs + interactive Model Picker + Crystallization Gaps + Matrix + Validator)
cargo run -- build-site --runs runs/suite-v1 --out docs --suite suites/suite-v1-launch.json
```

See [`scripts/trialproof_standard_v1.ipynb`](scripts/trialproof_standard_v1.ipynb) for a 3-cell contributor quickstart notebook.

## Interop (`trialproof-run-v1`)

Wire-compatible with [`durer`](https://github.com/david-engelmann/durer) (`durer trialproof-export`, `durer/tasks/tpl1_dsl.py`, `durer/train/headroom.py`, `durer trialproof-sweep`) as well as `verl`, `SkyRL`, `TRL`, `OpenRLHF`, and `Tinker`. See [`SPEC.md`](SPEC.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Open-Weight RSI Ecosystem

| Repository | Version | Role | Live Site |
| :--- | :--- | :--- | :--- |
| [`hardground`](https://github.com/david-engelmann/hardground) | `v1.1.0` | Verifiable task bundles, 8-world SQL vacuity filtering, grader fuzzing, DSSE attestations | — |
| [`durer`](https://github.com/david-engelmann/durer) | `v1.0.0` | Four-ring gated compounding RL &amp; Ring-0 Merkle commit daemon | [durer.online](https://durer.online/) |
| [`schlieren`](https://github.com/david-engelmann/schlieren) | `v0.5.1` | Zero-copy weight diffs, factorized LoRA interference, TV vs. Pinsker cards | [schlieren.durer.online](https://schlieren.durer.online/) |
| [`drypoint`](https://github.com/david-engelmann/drypoint) | `v0.3.1` | Standalone Lean `4.36.0` theorem library &amp; 5-kernel paranoid verifier | [drypoint.durer.online](https://drypoint.durer.online/) |
| **`trialproof`** | `v0.1.0` (`suite-v1`) | Open-weight malleability benchmark &amp; CN/US/EU 23-model leaderboard | [trialproof.dev](https://trialproof.dev/) |

## License

MIT — see [`LICENSE`](LICENSE).
