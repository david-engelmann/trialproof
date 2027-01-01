# Submitting `trialproof-run-v1` Records

`trialproof` accepts verified `trialproof-run-v1` JSON records from **any** RL or post-training stack: `durer`, `TRL`, `verl`, `OpenRLHF`, `SkyRL`, `Tinker`, or custom training loops. All derived statistics are recomputed fail-closed by `trialproof validate --strict`.

---

## 1. Required Fields (`trialproof-run-v1`)

| Field | Type / Constraint | Notes |
| :--- | :--- | :--- |
| `schema` | `"trialproof-run-v1"` | Exact schema string |
| `suite` | non-empty string | Default `"suite-v1"` |
| `model` | non-empty string | Base checkpoint Hugging Face ID |
| `task` | non-empty string | e.g. `tpl1_novel_dsl_v2`, `tpl1_novel_dsl`, `text2sql_heldout` |
| `split` | `"test"` (under `--strict`) | Non-empty string; `dev` allowed only for screening |
| `n` | integer `>= 30` | Paired evaluation sample size |
| `base_accuracy` | float in `[0.0, 1.0]` | Pre-RL base checkpoint accuracy |
| `cand_accuracy` | float in `[0.0, 1.0]` | Post-RL candidate checkpoint accuracy |
| `delta_pts` | float | Must equal `(cand_accuracy - base_accuracy) * 100` within `1e-3` |
| `error_reduction_ratio` | float | Must equal `(cand - base) / max(1 - base, 1e-9)` within `1e-3` |

### Strongly Recommended Measurement & Provenance Fields
- `manifest_sha256` — SHA-256 hex digest of the sealed evaluation dataset
- `tv_vs_base`, `kl_vs_base` — measured drift on fixed anchor prompts (enforces Pinsker `TV <= sqrt(KL/2) + 1e-4`)
- `malleability_per_tv`, `pinsker_looseness_x` — derived drift-efficiency metrics
- `paired_stats` — `{ z, mcnemar_p, e_value, discordant_gain, discordant_loss, promote? }` (`promote` is optional boolean; never inferred from KL)
- `grader_version` — e.g. `tpl1-v2`, `tpl1-strict-v2`, `tpl1-v1`, `text2sql-sqlite-v1`
- `region` (`CN` \| `US` \| `EU` \| `GLOBAL`), `lab`, `tier_class`, `regime` (`rlvr` \| `sft` \| `hybrid`), `track` (`standard-v1` \| `open-v1`)
- `quant_format` — e.g. `bf16`, `modelopt`, `mxfp4` (ASCII alphanumeric, `-`, `_`)
- `provenance_url` — public link to training logs, receipts, or archived artifacts
- `receipt` — optional Ring-0 Ed25519 receipt required for the `verified_receipt` evidence tier

---

## 2. Framework Export Workflows

### From `durer` (Native Exporter)
```bash
durer trialproof-export \
  --base-summary base/summary.json \
  --cand-summary cand/summary.json \
  --promotion evidence/promotion.json \
  --drift drift.json \
  --out my_run.json
```

### From `TRL`, `verl`, `OpenRLHF`, or `SkyRL`
After evaluating both the frozen base checkpoint and your trained candidate on the exact same `TPL-1` (`seed=3003`, `count=500`, `--version v2`) or SQL split:

1. **Compute paired outcomes** on every item $i \in \{1..n\}$:
   - `discordant_gain`: count where `base_i == 0` and `cand_i == 1`
   - `discordant_loss`: count where `base_i == 1` and `cand_i == 0`
   - Exact two-sided McNemar $p$-value, paired Wald $z$, and betting e-value
2. **Measure anchor drift** against the unedited base model on 256 fixed TPL-1 anchor prompts (or 512 SQL anchor prompts):
   - `tv_vs_base` = mean token-level total variation distance $\frac{1}{2}\sum_v |p(v) - q(v)|$
   - `kl_vs_base` = mean forward KL divergence $\sum_v p(v)\log(p(v)/q(v))$
   - Confirm `tv_vs_base <= sqrt(kl_vs_base / 2) + 1e-4`
3. **Serialize JSON** matching `trialproof-run-v1` (see [`examples/03_inspect_champion_record.sh`](../examples/03_inspect_champion_record.sh) for a live reference record).

```json
{
  "schema": "trialproof-run-v1",
  "suite": "suite-v1",
  "model": "org/model-name",
  "task": "tpl1_novel_dsl_v2",
  "split": "test",
  "n": 500,
  "manifest_sha256": "87b6f4ea5c7c6d9d712f11fd96e5b22bc79171cbc77d54509c203cffcf16c255",
  "base_accuracy": 0.154,
  "cand_accuracy": 0.916,
  "delta_pts": 76.2,
  "error_reduction_ratio": 0.900709,
  "tv_vs_base": 0.027737,
  "kl_vs_base": 0.196203,
  "malleability_per_tv": 2747.2537,
  "pinsker_looseness_x": 11.292,
  "repair_turns": 0,
  "vote_n": 1,
  "paired_stats": {
    "z": 39.970472294709914,
    "mcnemar_p": 4.060706939705155e-115,
    "e_value": 1.0541145179008136e+87,
    "discordant_gain": 381,
    "discordant_loss": 0,
    "promote": true
  },
  "framework": "trl",
  "grader_version": "tpl1-v2",
  "track": "open-v1",
  "provenance_url": "https://example.org/runs/my-run"
}
```

> **Tip:** You can also paste any draft JSON into the browser-side zero-CDN validator at [trialproof.dev/submit](https://trialproof.dev/submit) for instant schema and Pinsker feedback before running the CLI.

---

## 3. Validate, Ingest, and Rebuild Locally

Run the exact CLI pipeline before opening a pull request:

```bash
# 1. Strict schema, math, McNemar, Pinsker, and Ed25519 validation
cargo run -- validate --strict my_run.json

# 2. Ingest into the target runs directory (validates fail-closed again)
cargo run -- ingest my_run.json --dest runs/suite-v1 --strict

# 3. Rebuild the self-contained zero-CDN static site under docs/
cargo run -- build-site --runs runs/suite-v1 --out docs --suite suites/suite-v1-launch.json

# 4. Run full repository health check (all records, byte-exact docs/, 0 external CDNs)
cargo run -- doctor
```

Expected `doctor` output:
```text
DOCTOR_OK: 42 record(s) valid, 8 site files byte-exact, 0 external CDNs
```

---

## 4. Pull Request Checklist

- [ ] `cargo run -- validate --strict <your_file>.json` exits `0` with zero errors.
- [ ] Raw numbers are unmodified from evaluation export (no manual rounding adjustments).
- [ ] `provenance_url` resolves to public evaluation logs, receipts, or archived artifacts.
- [ ] `grader_version` and `manifest_sha256` match the exact harness and seed used (`tpl1-v2` strongly preferred for new runs).
- [ ] `docs/` was regenerated cleanly with `cargo run -- build-site` (no extra non-site files added to `docs/`).
- [ ] Verification commands pass:
  ```bash
  cargo fmt --check
  cargo clippy --all-targets -- -D warnings
  cargo test --locked
  cargo run -- doctor
  ```
- [ ] Zero external CDN URLs introduced in `docs/`, `web/`, or SVGs.
- [ ] Keep every file ASCII-clean where practical and include a concise PR summary stating model, hardware, training recipe, `delta_pts`, `TV`, `KL`, and `promote` verdict.
