# `TPL-1` Zero-Contamination Policy DSL

`TPL-1` (**Trialproof Policy Language v1**) is a deterministic, procedural, zero-contamination rule DSL built into `trialproof` (`src/dsl.rs`), mirrored bit-for-bit in `durer/tasks/tpl1_dsl.py` and in the browser-side TypeScript playground (`web/src/lib/tpl1.ts`). Because every task instance and test suite is synthesized on demand from a 64-bit seed, models cannot rely on pretraining memorization.

---

## 1. Grammar & Type System

A `TPL-1` program is a single line of ordered `WHEN ... => ...` rules separated by `;`, ending with a mandatory `ELSE => <action>` fallback (first matching rule wins):

```text
program := rule (";" rule)* ";" "ELSE" "=>" action
rule    := "WHEN" pred ("AND" pred)* "=>" action
pred    := field op value
op      := "==" | "!=" | ">=" | "<=" | ">" | "<" | "IN"
value   := int | bool | string | "[" elem ("," elem)* "]"
action  := "SET" scalar | "ADD" int | "MUL" int | "CLAMP" int int | "TAG" label
```

| Field | Type | Domain in Generator |
| :--- | :--- | :--- |
| `score` | `int` | `[0, 100]` |
| `age` | `int` | `[16, 69]` |
| `amount` | `int` | `[0, 500]` (target of `ADD`, `MUL`, `CLAMP`) |
| `tier` | `str` | `["bronze", "silver", "gold", "vip"]` |
| `region` | `str` | `["us", "eu", "cn", "jp"]` |
| `flagged` | `bool` | `true` \| `false` |

Tag actions draw from `["allow", "review", "deny", "fast", "hold", "esc"]`.

---

## 2. `tpl1-v1` vs. `tpl1-v2` Test-Case Generation

`suite-v1` launched with `tpl1-v1` (`tpl1_novel_dsl`, 35 of 41 records). While `tpl1-v1` eliminates memorization, sampling 5 random inputs per question can allow a candidate that omits or slightly mis-states a rare rule branch to pass all 5 cases.

`tpl1-v2` (`tpl1_novel_dsl_v2`, implemented in `src/dsl.rs::generate_tpl1_v2_examples`) closes that loophole while preserving the exact same `SplitMix64` program draw:

| Property | `tpl1-v1` (`--version v1`) | `tpl1-v2` (`--version v2`) |
| :--- | :--- | :--- |
| **Schema identifier** | `tpl1-dataset-v1` | `tpl1-dataset-v2` |
| **Tag labels** | Sampled with replacement | **4 distinct labels without replacement** |
| **Test cases per item** | **5 random inputs** | **10 (numeric) / 9 (tag) deterministic cases** |
| **Coverage guarantee** | Probabilistic random coverage | Hits **every rule**, the `ELSE` fallback, **both sides of every threshold boundary** (`score_hi - 1`, `score_lo`, `age_cut - 1`), wrong-tier/wrong-flag/wrong-region checks, both `r1` and `r2` branches, and `CLAMP` low/high bounds |
| **1-rule-deleted bypass** | Possible on rare branches | **0 of 1-rule-deleted programs pass** (numeric mode picks `amt_base` with all 4 rule outputs distinct) |
| **Champion record** | `qwen3-8b-klguard` (`22.60% -> 99.80%`, `2,398.2 pts/TV`) | `qwen3-8b-klguard-v2` (`15.40% -> 91.60%`, `TV=0.0277`, `2,747.3 pts/TV`, `promote: true`) |

> **Result on `Qwen/Qwen3-8B`:** Under stricter `tpl1-v2` grading (`0/500` missing-rule bypasses), raw candidate accuracy moves from `99.80%` (legacy) to **`91.60%`**, yet base accuracy drops from `22.60%` to **`15.40%`** and measured TV drops to **`0.0277`**, producing the highest certified malleability in `suite-v1` (**`2,747.3 pts/TV`**, `11.29x` below Pinsker).

---

## 3. Bit-Exact Rust / Python / TypeScript Parity

`trialproof/src/dsl.rs`, `durer/tasks/tpl1_dsl.py`, and `web/src/lib/tpl1.ts` share the exact same **SplitMix64** PRNG constants (verified by `web/tests/tpl1.test.mjs` against Rust test vectors on seeds `42` and `2026`):

```rust
self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
let mut z = self.state;
z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
z ^ (z >> 31)
```

### Verified Reference SHA-256 Manifest Digests

Generated directly by `cargo run -- dsl generate` (`examples` serialized via canonical JSON):

| Version | `seed` | `count` | Exact `manifest_sha256` |
| :--- | ---: | ---: | :--- |
| **`tpl1-v2`** | `3003` | `500` | `87b6f4ea5c7c6d9d712f11fd96e5b22bc79171cbc77d54509c203cffcf16c255` |
| **`tpl1-v2`** | `0` | `500` | `e1f36e6885d62125aa4db45a4caf26991e48bad9fe384148d730ece611bca1a2` |
| **`tpl1-v1`** | `42` | `200` | `1a27f045d11b8d969a96c9b754017889cd7f2f254ec15e6adf260281afaa3f72` |

*Note on run provenance:* `qwen3-8b-klguard-v2_tpl1_novel_dsl_v2_open-v1.json` records `manifest_sha256 = aeeeccb6f7165abe09cbd481ea42c0d30e906d6131d2d65dc2833e363e02a753` from `durer`'s sealed task-bundle export for `seed=0`; `tpl1-v1` `open-v1` runs record `9bb0b45b515c6d647657463630b067ea5166f4260d2eaf5609883ccb352ee5f1`.

Reproduce `tpl1-v2` locally with [`examples/02_generate_tpl1_v2.sh`](../examples/02_generate_tpl1_v2.sh):
```bash
cargo run -- dsl generate --seed 3003 --count 500 --version v2 \
  --out /tmp/tpl1_v2.jsonl --manifest /tmp/tpl1_v2_manifest.json
```

---

## 4. Grader Versions & Harmony / Parser Notes

Every `trialproof-run-v1` record discloses its exact `grader_version` so comparisons remain transparent across harness hardening milestones:

- **`tpl1-v2`**: Strict branch-and-boundary-covering test suite (`10/9` deterministic cases per item, `0/500` missing-rule bypasses). Used on `qwen3-8b-klguard-v2_tpl1_novel_dsl_v2_open-v1`.
- **`tpl1-strict-v2`**: Strict single-line response extraction and Harmony chat-template parsing over `tpl1_novel_dsl`. Used across the `open-v1` targeted ablations. Notably, **`openai/gpt-oss-20b` (`mxfp4`)** scored `0.00% -> 0.00%` under pre-Harmony `tpl1-v1` parsing on `standard-v1`, then jumped to **`4.20% -> 53.40%`** (`+49.20 pts`, `TV=0.0626`, `786.4 pts/TV`, `promote: true`) once Harmony formatting was enabled (`truncated_frac = 0.464`).
- **`tpl1-v1`**: Initial `standard-v1` 5-random-case harness (also retained on `thinkingmachines/Inkling-2-Mini` `standard-v1` pre-Harmony runs).
- **`tpl1-legacy-v1`**: Pre-`3693d6b` legacy grader retained solely on `qwen3-8b-klguard_tpl1_novel_dsl_open-v1` with explicit `grader_version` disclosure.
- **`text2sql-sqlite-v1`**: Deterministic SQLite execution grader for the 5 SQL runs (`512` anchor prompts).

You can experiment interactively with `TPL-1` parsing, generation, and live evaluation inside the zero-CDN browser lab at [trialproof.dev/tpl1](https://trialproof.dev/tpl1).
