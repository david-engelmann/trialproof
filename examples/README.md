# Runnable `trialproof` Examples

Three self-contained shell scripts demonstrating validation, deterministic `TPL-1` v2 dataset generation, and champion record inspection. Run from anywhere inside the repo (or anywhere on disk — each script resolves the repo root automatically).

| Script | Purpose |
| :--- | :--- |
| [`01_validate_and_rank.sh`](01_validate_and_rank.sh) | Runs `doctor`, prints the 23-model CN/US/EU launch matrix, and prints the ranked `suite-v1` leaderboard sorted by `malleability`. |
| [`02_generate_tpl1_v2.sh`](02_generate_tpl1_v2.sh) | Generates deterministic `tpl1-v2` (`seed=3003`, `count=500`) into a temp directory and asserts the exact SHA-256 manifest digest (`87b6f4ea...16c255`). |
| [`03_inspect_champion_record.sh`](03_inspect_champion_record.sh) | Strictly validates the `Qwen/Qwen3-8B` `tpl1-v2` champion record (`runs/suite-v1/qwen3-8b-klguard-v2_tpl1_novel_dsl_v2_open-v1.json`) and prints its full JSON payload. |

## Usage

```bash
bash examples/01_validate_and_rank.sh
bash examples/02_generate_tpl1_v2.sh
bash examples/03_inspect_champion_record.sh
```
