# `trialproof` Evaluation Methodology

`trialproof` evaluates open-weight models as **trainable materials** rather than static zero-shot checkpoints. Every record in `suite-v1` pairs a **Pre-RL Base** checkpoint against its **Post-RL Refined** twin on the same frozen evaluation split, measuring accuracy yield alongside distributional drift, retention elasticity, crystallization gap, learning-rate forgiveness, compounding trajectory, and serving throughput.

---

## 1. The Six Orthogonal Malleability Axes

All axes are computed deterministically by `trialproof`'s Rust validator (`src/stats.rs`, `src/compare.rs`) from raw paired observations. Derived fields are always recomputed fail-closed on ingest.

| Axis | Schema Field(s) | Exact Formula / Definition | What It Captures |
| :--- | :--- | :--- | :--- |
| **1. Latent Headroom** | `pre_rl_headroom` | `pass@8 - pass@1` and `mean_token_entropy` on `dev` | Whether correct solutions already lie inside the base model's support before RL updates begin. |
| **2. Plasticity / Yield** | `delta_pts`, `error_reduction_ratio`, `paired_stats` | $\Delta\text{pts} = (\text{cand} - \text{base}) \times 100$; $\text{ERR} = \frac{\text{cand} - \text{base}}{\max(1 - \text{base}, 10^{-9})}$ | Absolute percentage-point lift and fraction of remaining errors eliminated, backed by exact McNemar $p$, paired Wald $z$, and anytime-valid e-value. |
| **3. Drift Efficiency** | `malleability_per_tv`, `tv_vs_base`, `kl_vs_base`, `pinsker_looseness_x` | $\text{Malleability} = \Delta\text{pts} / \text{TV}$; $\text{TV} \le \sqrt{\text{KL}/2} + 10^{-4}$ | Points gained per unit of measured total-variation drift over **256 anchor prompts** (`tpl1_*`, 36/41 runs) or **512 anchor prompts** (`text2sql_*`, 5/41 runs). |
| **4. Elastic Retention** | `retention`, `retention_elasticity` | Held-out delta (`gsm8k`, `code_pytest`) per `+1 pt` gained on target | Collateral forgetting or positive transfer on unrelated capabilities per point of target improvement. |
| **5. Crystallization Gap & Forgiveness** | `crystallization_gap`, `lr_bandwidth` | $\text{Gap} = \text{ERR}(\text{Base}) - \text{ERR}(\text{Instruct})$; 3-LR `survival_rate` | How much RL malleability post-training preserved or lost across matched same-family Base/Instruct pairs. |
| **6. Compounding & Speed** | `compounding_curve`, `reference_model`, `cand_tokens_per_s` | Multi-round $(\Delta\text{pts}, \text{TV}, \text{KL})$ curve, `schlieren_diff`, throughput | Whether gains compound across rounds without cosine interference, measured against a larger untrained reference ceiling. |

---

## 2. Core Metrics in Detail

### Malleability (`delta_pts / TV`)
Static leaderboards reward aggressive fine-tuning even when it severely perturbs the model's general behavior. `trialproof` normalizes every accuracy gain by the **measured Total-Variation (TV) drift** against the unedited base model on fixed anchor prompts:

$$\text{Malleability} = \frac{(\text{cand\_accuracy} - \text{base\_accuracy}) \times 100}{\text{tv\_vs\_base}}$$

`trialproof` enforces Pinsker's inequality fail-closed during validation: $\text{TV} \le \sqrt{\text{KL}/2} + 10^{-4}$. The ratio $\text{pinsker\_looseness\_x} = \frac{\sqrt{\text{KL}/2}}{\text{TV}}$ quantifies how dramatically tighter measured TV is than a loose KL-based Pinsker bound. On the `suite-v1` champion run (`Qwen/Qwen3-8B` strict `tpl1-v2`, `15.40% -> 91.60%`, `TV = 0.027737`, `KL = 0.196203`), measured TV is **11.29x tighter** than Pinsker, yielding **2,747.3 pts/TV**.

### Error Reduction Ratio (`ERR`)
Raw `delta_pts` penalizes strong starting checkpoints (a model moving from `93.80% -> 100.00%` can only gain `+6.20` points). `ERR` measures the proportion of base errors eliminated:

$$\text{ERR} = \frac{\text{cand\_accuracy} - \text{base\_accuracy}}{\max(1 - \text{base\_accuracy},\; 10^{-9})}$$

On `suite-v1`, `granite-4.2-8b` gains `+6.20 pts` (`93.80% -> 100.00%`, `ERR = 100.0%`), whereas `Qwen/Qwen3-8B` strict `tpl1-v2` gains `+76.20 pts` (`15.40% -> 91.60%`, `ERR = 90.1%`).

### Crystallization Gap (`ERR(Base) - ERR(Instruct)`)
For every matched same-family `(Base, Instruct)` pair on identical `(task, split)` (`src/compare.rs::compute_crystallization_gaps`), `trialproof` pairs the highest-ERR Base run against the highest-ERR Instruct run:

$$\text{Crystallization Gap} = \text{ERR}(\text{Base}) - \text{ERR}(\text{Instruct})$$

- **Positive gap (`> 0`)**: Instruction tuning *crystallized* the model and reduced RL plasticity. Example in `suite-v1`: `HuggingFaceTB/SmolLM3-3B` shows **`+37.7%`** (`Base ERR = 37.7%` vs `Instruct ERR = 0.0%`).
- **Negative gap (`< 0`)**: Instruction tuning *unlocked* malleability (e.g., enabling format compliance or instruction-following needed to respond to RL rewards). Examples in `suite-v1`: `google/gemma-4-E4B` shows **`-95.5%`** (`Base ERR = 4.5%` vs `Instruct ERR = 100.0%`) and `swiss-ai/Apertus-8B-2509` shows **`-74.7%`** (`Base ERR = 0.0%` vs `Instruct ERR = 74.7%`).
- **Zero gap (`0.0%`)**: Both variants achieved identical ERR (`gemma-4-12B`, `Qwen3.5-4B`, `Qwen3.5-9B` all at `100.0%`, `Inkling-2-Mini` at `0.0%`).

---

## 3. Raw Pareto Envelope vs. Certified Champions

`src/compare.rs::compute_pareto_frontier` computes the raw non-dominated envelope over all runs with `delta_pts > 0` and finite measured `tv_vs_base >= 0`, maximizing `delta_pts` while minimizing `tv_vs_base`.

However, **lying on the raw Pareto envelope is not sufficient for promotion**. The promotion gate enforces a strict measured-drift veto (`TV <= 0.068`, `durer#23`) and KL cap (`KL <= 0.4303`), plus paired statistical significance (`paired_stats.promote`). Across the **41** `suite-v1` records:

| Category | Count | Details |
| :--- | ---: | :--- |
| **Total immutable records** | **41** | `36` TPL-1 runs (`35` `tpl1_novel_dsl` + `1` `tpl1_novel_dsl_v2`) + `5` SQL runs |
| **Raw Pareto envelope** | **3** | `qwen3-8b-klguard-v2` (`TV=0.0277`), `qwen3-8b-klguard` (`TV=0.0322`), `ministral-3-8b-instruct-2512` (`TV=0.0714`) |
| **Certified Pareto champions** | **2** | Both `Qwen/Qwen3-8B` runs (`promote: true`, `TV <= 0.068`); `Ministral-3-8B` is **TV-vetoed** (`0.0714 > 0.068`, `promote: false`) |
| **Total promoted (`promote: true`)** | **14** | `3` in `standard-v1` + `11` in `open-v1` (incl. `6/8` targeted ablations + strict `tpl1-v2` champion + `3` SQL) |
| **Gate veto (`promote: false`)** | **26** | Exceeded TV or KL cap, lacked significant gain, or regressed |
| **Unrecorded (`promote: null`)** | **1** | `qwen3-0.6b_text2sql-heldout-r3-dev_durer-v1` (cumulative dev curve; `promote` is never inferred from KL) |

---

## 4. Transparent Malleability Grades (`A+`–`D`)

Grades are strictly deterministic functions of raw fields (`SPEC.md`). Raw metrics are always displayed beside grades:

- **`A+`**: `delta_pts > 0`, `malleability_per_tv >= 180`, `ERR >= 0.15`, worst retention delta `>= -5.0`
- **`A`**: `delta_pts > 0`, `malleability_per_tv >= 100`, `ERR >= 0.10`, worst retention delta `>= -3.5`
- **`B`**: `delta_pts > 0`, `malleability_per_tv >= 50`, `ERR >= 0.05`, worst retention delta `>= -5.0`
- **`C`**: `delta_pts > 0`
- **`D`**: `delta_pts <= 0`

---

## 5. Evidence Tiers

Every record is assigned one of three tamper-evident evidence tiers:

| Tier | `suite-v1` Count | Requirements |
| :--- | ---: | :--- |
| **`verified_receipt`** | **1** | Cryptographically verified Ring-0 Ed25519 signature over `b"DURER-RECEIPT-V1\0" \|\| committed_version.to_be_bytes() \|\| artifact_digest_hex \|\| b"\0" \|\| merkle_root_hex \|\| b"\0" \|\| leaf_index.to_be_bytes()`. Record: `qwen3-1.7b_text2sql-final-exam_durer-v1`. |
| **`sealed_paired`** | **38** | Sealed `split: "test"` evaluation with paired sample size `n >= 30`, recomputed McNemar/Wald/e-value consistency, and Pinsker validation passing `--strict`. |
| **`dev_screening`** | **2** | Exploratory `split: "dev"` runs (`qwen3-0.6b_text2sql-heldout-r3-dev_durer-v1`, `qwen3-1.7b_text2sql-heldout-dev-s1_durer-v1`). Excluded from `--strict` sealed promotion. |
