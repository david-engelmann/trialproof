# `trialproof` Specification (`trialproof-run-v1` & `TPL-1`)

## 1. Purpose

`trialproof` defines a framework-agnostic JSON wire contract for evaluating how effectively an open-weight model improves under gated RL or SFT at a measured distributional drift budget.

## 2. Canonical Record Fields (`trialproof-run-v1`)

### Required
- `schema`: `"trialproof-run-v1"`
- `suite`: Non-empty suite identifier (default `"suite-v1"`)
- `model`: Non-empty base checkpoint ID
- `task`, `split`: Non-empty strings (`"test"` required under `--strict`)
- `n`: Paired sample size (`n >= 30`)
- `base_accuracy`, `cand_accuracy`: Finite probabilities in `[0.0, 1.0]`
- `delta_pts`: Must equal `(cand_accuracy - base_accuracy) * 100` within `1e-3`
- `error_reduction_ratio`: Must equal `(cand_accuracy - base_accuracy) / max(1 - base_accuracy, 1e-9)` within `1e-3`

### Optional Measurement, Roster & Provenance Fields
- `manifest_sha256`, `tv_vs_base`, `kl_vs_base` (Pinsker `TV <= sqrt(KL/2) + 1e-4` enforced), `malleability_per_tv`, `pinsker_looseness_x`
- `base_tokens_per_s`, `cand_tokens_per_s`, `repair_turns`, `vote_n`
- `paired_stats`: `{ z, mcnemar_p, e_value, discordant_gain, discordant_loss, promote? }` (`promote` is optional: `true` = `Promoted`, `false` = `Gate Veto`, omitted/`null` = unrecorded `—`; never inferred from `kl_vs_base`)
- `reference_model`, `retention`, `receipt` (Ring-0 Ed25519 signature cryptographically verified over `b"DURER-RECEIPT-V1\0" || committed_version.to_be_bytes() || artifact_digest_hex || b"\0" || merkle_root_hex || b"\0" || leaf_index.to_be_bytes()`; `VerifiedReceipt` tier requires valid signature)
- `grader_version`: Optional grader / harness version identifier (e.g., `tpl1-v1`, `tpl1-legacy-v1`, `tpl1-strict-v2`, `text2sql-sqlite-v1`)
- `region` (`CN` | `US` | `EU` | `GLOBAL`), `lab`, `tier_class` (`tier1_edge_1_4b` | `tier2_workstation_7_9b` | `tier3_flagship_20_26b`), `regime` (`rlvr` | `sft` | `hybrid`), `track` (`standard-v1` | `open-v1`)
- `quant_format`: Optional checkpoint weight precision / quantization identifier (non-empty ASCII alphanumeric, `-`, or `_`; e.g., `bf16`, `modelopt`, `mxfp4`) — supported on both `trialproof-run-v1` records and `trialproof-suite-v1` launch matrix model specs
- `pre_rl_headroom`: `{ pass_at_1, pass_at_k, k >= 2, headroom_gap_pts, mean_token_entropy, n }`
- `lr_bandwidth`: `{ lrs_tested, lrs_improved, lrs_diverged, selected_lr, survival_rate }`
- `compounding_curve`: Strictly increasing rounds with `{ round, cand_accuracy, delta_pts, tv_vs_base, kl_vs_base, promoted, mean_abs_cosine_interference }`
- `schlieren_diff`: `{ stable_rank, intruder_dims, max_singular_ratio, diff_card_url }` (`diff_card_url`, when present, must be a valid `https://` URL)
- `quantization_fidelity`: `{ quant_format, quant_accuracy, retention_frac }`

## 3. Transparent Malleability Grades (`A+`–`D`)

Computed deterministically from raw fields (raw numbers are always shown alongside grades):
- **`A+`**: `delta_pts > 0`, `malleability_per_tv >= 180`, `ERR >= 0.15`, worst retention delta `>= -5.0`
- **`A`**: `delta_pts > 0`, `malleability_per_tv >= 100`, `ERR >= 0.10`, worst retention delta `>= -3.5`
- **`B`**: `delta_pts > 0`, `malleability_per_tv >= 50`, `ERR >= 0.05`, worst retention delta `>= -5.0`
- **`C`**: `delta_pts > 0`
- **`D`**: `delta_pts <= 0`

## 4. `TPL-1` Zero-Contamination Policy DSL

Ordered rules separated by `;` with a mandatory trailing `ELSE` fallback:
```text
program := rule (";" rule)* ";" "ELSE" "=>" action
rule    := "WHEN" pred ("AND" pred)* "=>" action
pred    := field ("=="|"!="|">="|"<="|">"|"<"|"IN") value
action  := "SET" scalar | "ADD" int | "MUL" int | "CLAMP" int int | "TAG" label
```
Fields: `score` (int), `age` (int), `amount` (int), `tier` (str), `region` (str), `flagged` (bool).
Both `trialproof/src/dsl.rs` and `durer/tasks/tpl1_dsl.py` share identical SplitMix64 constants for bit-exact dataset parity. `suite-v1` (`tpl1_novel_dsl`) scores whether an answer **passes all 5 test cases** (random inputs). `tpl1-v2` (`tpl1_novel_dsl_v2`, generated via `cargo run -- dsl generate --version v2`) draws 4 distinct labels without replacement for tag programs and emits 10 (numeric) or 9 (tag) branch- and boundary-covering test cases per question so 0 of 1-rule-deleted programs pass.
