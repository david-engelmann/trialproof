<p align="center">
  <img src="assets/trialproof-banner.jpg" alt="trialproof — Open-Weight Model Malleability &amp; Refinability Benchmark" width="100%"/>
</p>

<h1 align="center">trialproof</h1>

<p align="center">
  <strong>Open-weight model malleability &amp; refinability benchmark — pairing every Pre-RL Base model against its Post-RL twin on frozen, zero-contamination splits with fail-closed Rust validation.</strong>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/trialproof/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/trialproof/actions/workflows/ci.yml/badge.svg" alt="CI"/></a>
  <a href="https://github.com/david-engelmann/trialproof/actions/workflows/pages.yml"><img src="https://github.com/david-engelmann/trialproof/actions/workflows/pages.yml/badge.svg" alt="Build Leaderboard Site"/></a>
  <a href="https://trialproof.dev/"><img src="https://img.shields.io/badge/leaderboard-trialproof.dev-1d4ed8" alt="Live Leaderboard"/></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2dd4bf" alt="License: MIT"/></a>
</p>

<p align="center">
  <a href="https://trialproof.dev/"><strong>trialproof.dev</strong></a> ·
  <a href="https://trialproof.dev/leaderboard">Leaderboard</a> ·
  <a href="https://trialproof.dev/crystallization">Crystallization Gaps</a> ·
  <a href="https://trialproof.dev/tpl1">TPL-1 Playground</a> ·
  <a href="https://trialproof.dev/submit">Submit Validator</a>
</p>

---

<p align="center">
  <a href="https://trialproof.dev/">
    <img src="assets/money-shot-overview.png" alt="trialproof.dev live overview dashboard showing suite-v1 metrics and launch matrix" width="100%"/>
  </a>
</p>

<p align="center">
  <a href="https://trialproof.dev/leaderboard">
    <img src="assets/money-shot-frontier.png" alt="trialproof.dev interactive Malleability Frontier plotting paired accuracy gain against measured TV drift" width="100%"/>
  </a>
</p>

## Key Empirical Findings (`suite-v1` · 41 Immutable Records · 23/23 Models)

- **Strict `tpl1-v2` Champion at 11.29x Below Pinsker:** Under deterministic branch-and-boundary-covering grading (`10/9` cases/item, `0/500` missing-rule bypasses), **`Qwen/Qwen3-8B`** improves from **`15.40% → 91.60%`** (`+76.20 pts`, `ERR 90.1%`, `381/0`, `z = 39.97`) at just **`TV = 0.0277`** (`KL = 0.1962`, `11.29x` tighter than Pinsker) — setting the certified peak of **`2,747.3 pts/TV`** (`promote: true`).
- **`klguard` + `best_in_budget` Rescues 6 of 8 `open-v1` Ablations:** Adding early KL-cap stopping and best-in-budget adapter selection lifts **`6/8`** targeted `open-v1` runs to `promote: true`, including **`openai/gpt-oss-20b` (`mxfp4`)** under Harmony parsing (`0.00% → 0.00%` pre-Harmony to **`4.20% → 53.40%`**, `+49.20 pts`, `TV = 0.0626`, `786.4 pts/TV`, `promote: true`).
- **Crystallization Gap Spans +37.7% to −95.5%:** Across `7` matched `(Base, Instruct)` pairs (`ERR(Base) − ERR(Instruct)`), instruction tuning *crystallizes* **`HuggingFaceTB/SmolLM3-3B`** (**`+37.7%`**: `37.7%` vs `0.0%`) yet *unlocks* malleability in **`google/gemma-4-E4B`** (**`−95.5%`**: `4.5%` vs `100.0%`) and **`swiss-ai/Apertus-8B-2509`** (**`−74.7%`**: `0.0%` vs `74.7%`).
- **TV Veto Separates Raw Envelope from Certified Champions:** Of **`41`** verified records (**`36` TPL-1** / **`5` SQL**; **`1`** `verified_receipt`, **`38`** `sealed_paired`, **`2`** `dev_screening`), **`3`** lie on the raw `(TV, delta_pts)` Pareto envelope, while only **`2`** are **certified Pareto champions** (both `Qwen/Qwen3-8B`). `mistralai/Ministral-3-8B-Instruct-2512` (`0.00% → 100.00%`, `TV = 0.0714 > 0.068`, `1,399.8 pts/TV`) is **TV-vetoed** (`promote: false`).

## Top Certified Champions (`promote: true` · Top 10 of 14 Promoted)

| # | Model | Reg | Task / Track (`n = 500`, `test`) | Base → Cand | Gain | ERR | TV | Malleability (`Δ/TV`) | Grade |
| :-: | :--- | :-: | :--- | :---: | ---: | ---: | ---: | ---: | :-: |
| 1 | **`Qwen/Qwen3-8B`** | `CN` | `tpl1_novel_dsl_v2` (`open-v1`, `tpl1-v2`) | `15.40% → 91.60%` | **`+76.20`** | `90.1%` | **`0.0277`** | **`2,747.3*`** | `A+` |
| 2 | **`Qwen/Qwen3-8B`** | `CN` | `tpl1_novel_dsl` (`open-v1`, `tpl1-legacy-v1`) | `22.60% → 99.80%` | **`+77.20`** | `99.7%` | **`0.0322`** | **`2,398.2*`** | `A+` |
| 3 | **`google/gemma-4-12B-it`** | `US` | `tpl1_novel_dsl` (`open-v1`, `klguard`) | `49.60% → 100.00%` | `+50.40` | `100.0%` | `0.0344` | `1,465.8` | `A+` |
| 4 | **`google/gemma-4-12B`** | `US` | `tpl1_novel_dsl` (`open-v1`, `klguard`) | `24.80% → 99.40%` | `+74.60` | `99.2%` | `0.0526` | `1,417.2` | `A+` |
| 5 | **`google/gemma-4-E4B-it`** | `US` | `tpl1_novel_dsl` (`open-v1`, `klguard`) | `52.40% → 100.00%` | `+47.60` | `100.0%` | `0.0405` | `1,175.3` | `A+` |
| 6 | **`swiss-ai/Apertus-8B-Instruct-2509`** | `EU` | `tpl1_novel_dsl` (`standard-v1`) | `52.60% → 88.00%` | `+35.40` | `74.7%` | `0.0390` | `907.6` | `A+` |
| 7 | **`microsoft/Phi-4-mini-instruct`** | `US` | `tpl1_novel_dsl` (`standard-v1`) | `3.60% → 52.40%` | `+48.80` | `50.6%` | `0.0550` | `886.6` | `A+` |
| 8 | **`Qwen/Qwen3-1.7B`** | `CN` | `tpl1_novel_dsl` (`open-v1`, `CISPO`) | `10.80% → 52.40%` | `+41.60` | `46.6%` | `0.0479` | `868.5` | `A+` |
| 9 | **`openai/gpt-oss-20b`** | `US` | `tpl1_novel_dsl` (`open-v1`, Harmony `mxfp4`) | `4.20% → 53.40%` | `+49.20` | `51.4%` | `0.0626` | `786.4` | `A+` |
| 10 | **`mistralai/Ministral-3-3B-Instruct-2512`** | `EU` | `tpl1_novel_dsl` (`open-v1`, `lr=2e-5`) | `23.80% → 52.40%` | `+28.60` | `37.5%` | `0.0552` | `517.9` | `A+` |

<sub>`*` = certified Pareto champion (`TV ≤ 0.068`, `promote: true`). Total `suite-v1`: `41` records · `14` promoted (`3` `standard-v1` + `11` `open-v1`, incl. `3` SQL runs) · `26` gate-vetoed · `1` unrecorded (`promote: null`). Browse, filter, and sort all 41 records interactively at <a href="https://trialproof.dev/leaderboard">trialproof.dev/leaderboard</a>.</sub>

<details>
<summary><strong>Preview generated SVG charts (Malleability Frontier · Scaling Curve · CN/US/EU Matrix)</strong></summary>
<br/>
<p align="center">
  <a href="https://trialproof.dev/"><img src="docs/assets/malleability-frontier.svg" alt="trialproof Malleability Frontier SVG" width="100%"/></a>
</p>
<p align="center">
  <a href="https://trialproof.dev/"><img src="docs/assets/scaling-curve.svg" alt="trialproof Scaling Curve SVG" width="100%"/></a>
</p>
<p align="center">
  <a href="https://trialproof.dev/"><img src="docs/assets/region-matrix.svg" alt="trialproof CN US EU Launch Matrix SVG" width="100%"/></a>
</p>
</details>

## Six Orthogonal Axes

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/methodology-dark.svg"/>
    <source media="(prefers-color-scheme: light)" srcset="assets/methodology-light.svg"/>
    <img src="assets/methodology-light.svg" alt="trialproof Paired Base-vs-Post-RL Twin Protocol diagram" width="100%"/>
  </picture>
</p>

| Axis | Field(s) | Formula / Anchor Scope |
| :--- | :--- | :--- |
| **1. Latent Headroom** | `pre_rl_headroom` | Pre-RL `pass@8 − pass@1` and `mean_token_entropy` on `dev` |
| **2. Plasticity / Yield** | `delta_pts`, `error_reduction_ratio`, `paired_stats` | Paired lift, ERR, Wald `z`, exact McNemar `p`, anytime e-value |
| **3. Drift Efficiency** | `malleability_per_tv`, `tv_vs_base`, `kl_vs_base` | `delta_pts / TV` (`256` anchors on `36` TPL-1 runs; `512` anchors on `5` SQL runs; Pinsker enforced) |
| **4. Elastic Retention** | `retention`, `retention_elasticity` | Held-out deltas (`gsm8k`, `code_pytest`) per `+1 pt` target gain |
| **5. Crystallization & Forgiveness** | `crystallization_gap`, `lr_bandwidth` | `ERR(Base) − ERR(Instruct)` across `7` matched pairs + 3-LR survival |
| **6. Compounding & Speed** | `compounding_curve`, `schlieren_diff`, `cand_tokens_per_s` | Multi-round gain/TV curve, weight-diff card, serving throughput |

## Opening Three-Tier CN / US / EU Matrix (23/23 Models Covered)

| Tier | Compute Footprint | Models (`Apache-2.0` / `MIT`, `23` total) |
| :--- | :--- | :--- |
| **Tier 1 · Edge (`0.6B–4B`)** | Single L4 24GB | **CN:** `Qwen3-0.6B`, `Qwen3-1.7B`, `Qwen3.5-4B` (+ `-Base`) · **US:** `gemma-4-E4B` (+ `-it`), `Phi-4-mini-instruct`, `SmolLM3-3B` (+ `-Base`) · **EU:** `Ministral-3-3B-Instruct-2512` |
| **Tier 2 · Workstation (`7B–12B`)** | Single A100 40GB | **CN:** `Qwen3-8B`, `Qwen3.5-9B` (+ `-Base`) · **US:** `Olmo-3-1025-7B`, `granite-4.2-8b`, `gemma-4-12B` (+ `-it`) · **EU:** `Ministral-3-8B-Instruct-2512`, `Apertus-8B-2509` (+ `-Instruct-2509`) |
| **Tier 3 · Flagship (`20B–26B`)** | Single A100 80GB | **US:** `Inkling-2-Mini` (+ `-Base`, `26.4B`, `modelopt`), `gpt-oss-20b` (`20.9B`, `mxfp4`) |

## 60-Second Quickstart

```bash
# 1. Verify all 41 records, byte-exact docs/ (8 files), and zero external CDNs
cargo run -- doctor

# 2. Print the 23-model CN/US/EU launch matrix and ranked leaderboard
cargo run -- matrix --suite suites/suite-v1-launch.json --runs runs/suite-v1
cargo run -- leaderboard runs/suite-v1 --sort malleability

# 3. Generate deterministic zero-contamination TPL-1 v2 (9-10 branch/boundary tests/item)
cargo run -- dsl generate --seed 3003 --count 500 --version v2 \
  --out /tmp/tpl1_v2.jsonl --manifest /tmp/tpl1_v2_manifest.json

# 4. Rebuild the self-contained zero-CDN static site
cargo run -- build-site --runs runs/suite-v1 --out docs --suite suites/suite-v1-launch.json
```

## Guides & Runnable Examples

| Resource | Description |
| :--- | :--- |
| [`guides/METHODOLOGY.md`](guides/METHODOLOGY.md) | All 6 axes, Malleability `Δ/TV`, ERR, Crystallization Gap, raw vs. certified Pareto, evidence tiers |
| [`guides/TPL1_DSL.md`](guides/TPL1_DSL.md) | Zero-contamination DSL grammar, `v1` vs `v2` boundary coverage, bit-exact SHA-256 parity, Harmony notes |
| [`guides/SUBMITTING_RUNS.md`](guides/SUBMITTING_RUNS.md) | Exporting `trialproof-run-v1` from `durer`, `TRL`, `verl`, `OpenRLHF`, `SkyRL`, and PR checklist |
| [`examples/01_validate_and_rank.sh`](examples/01_validate_and_rank.sh) | Runs `doctor`, `matrix`, and `leaderboard --sort malleability` |
| [`examples/02_generate_tpl1_v2.sh`](examples/02_generate_tpl1_v2.sh) | Generates `tpl1-v2` (`seed=3003`, `count=500`) and asserts exact SHA-256 manifest digest |
| [`examples/03_inspect_champion_record.sh`](examples/03_inspect_champion_record.sh) | Strictly validates and prints the `Qwen/Qwen3-8B` `tpl1-v2` champion record |
| [`SPEC.md`](SPEC.md) · [`CONTRIBUTING.md`](CONTRIBUTING.md) | Full wire contract specification and contributor integrity policy |

## Open-Weight RSI Ecosystem

| Repository | Version | Live Site | Role |
| :--- | :---: | :--- | :--- |
| [`hardground`](https://github.com/david-engelmann/hardground) | `v1.1.0` | [hardground.durer.online](https://hardground.durer.online/) | Pre-loop verifiable task bundles, 8-world SQL vacuity filtering, adversarial grader fuzzing, DSSE attestations |
| [`durer`](https://github.com/david-engelmann/durer) | `v1.0.0` | [durer.online](https://durer.online/) | Four-ring gated compounding RL, Rust Ring-0 Merkle commit daemon, Lean `4.36.0` measured-TV proofs |
| [`schlieren`](https://github.com/david-engelmann/schlieren) | `v0.5.1` | [schlieren.durer.online](https://schlieren.durer.online/) | Zero-copy weight diffs, factorized LoRA chain interference, TV vs. Pinsker optical cards |
| [`drypoint`](https://github.com/david-engelmann/drypoint) | `v0.4.0` | [drypoint.durer.online](https://drypoint.durer.online/) | Standalone Lean `4.36.0` theorem library (16 modules, 87 theorems) &amp; 5-kernel paranoid Rust verifier |
| **`trialproof`** | `suite-v1` (41 runs) | [trialproof.dev](https://trialproof.dev/) | Open-weight model malleability &amp; refinability benchmark across 23 CN/US/EU models (TPL-1 zero-contamination DSL) |

## License

MIT — see [`LICENSE`](LICENSE).
