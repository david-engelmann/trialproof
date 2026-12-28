import { useMemo, useState } from "react";
import { fmtNum, fmtPct, fmtSigned, RECORD_BY_ID } from "../lib/data";
import { KL_GATE_MAX, TV_GATE_MAX } from "../lib/picker";
import { validateRunJson } from "../lib/validator";

const PRESETS: { label: string; getJson: () => string }[] = [
  {
    label: "Valid Promoted (Qwen3-8B open-v1)",
    getJson: () =>
      JSON.stringify(
        RECORD_BY_ID.get("qwen3-8b-klguard_tpl1_novel_dsl_open-v1")?.record ?? {},
        null,
        2
      ),
  },
  {
    label: "KL Veto (Qwen3-8B standard-v1)",
    getJson: () =>
      JSON.stringify(
        RECORD_BY_ID.get("qwen3-8b_tpl1_novel_dsl_standard-v1")?.record ?? {},
        null,
        2
      ),
  },
  {
    label: "Invalid Pinsker + Tampered Δ",
    getJson: () =>
      JSON.stringify(
        {
          schema: "trialproof-run-v1",
          suite: "suite-v1",
          model: "example/Broken-Model-7B",
          task: "tpl1_novel_dsl",
          split: "test",
          n: 500,
          base_accuracy: 0.2,
          cand_accuracy: 0.5,
          delta_pts: 45.0,
          error_reduction_ratio: 0.375,
          tv_vs_base: 0.35,
          kl_vs_base: 0.05,
          region: "US",
          track: "open-v1",
          schlieren_diff: {
            stable_rank: 4.2,
            diff_card_url: "http://insecure.example.com/card",
          },
        },
        null,
        2
      ),
  },
];

export function SubmitValidatorPage() {
  const [rawJson, setRawJson] = useState<string>(() => PRESETS[0].getJson());

  const result = useMemo(() => validateRunJson(rawJson), [rawJson]);

  return (
    <div>
      <section className="hero">
        <span className="eyebrow">Interactive Schema Validator · trialproof-run-v1</span>
        <h1 className="page-title">Validate &amp; Submit a Benchmark Run</h1>
        <p className="page-lead">
          Paste any <code>trialproof-run-v1</code> JSON record to verify
          schema fields, recomputed <code>delta_pts</code>,{" "}
          <code>error_reduction_ratio</code>, <code>malleability_per_tv</code>,
          Pinsker bound <code>TV ≤ √(KL/2)</code>, KL/TV promotion gates, and{" "}
          <code>https://</code> <code>schlieren_diff.diff_card_url</code>{" "}
          enforcement before opening a PR.
        </p>
      </section>

      <div className="filter-bar">
        <span className="mono" style={{ fontSize: 11, fontWeight: 700, color: "var(--ink-3)" }}>
          LOAD PRESET:
        </span>
        {PRESETS.map((p) => (
          <button
            key={p.label}
            type="button"
            className="chip"
            onClick={() => setRawJson(p.getJson())}
          >
            {p.label}
          </button>
        ))}
      </div>

      <section className="two-col" style={{ marginBottom: 18 }}>
        <div className="panel">
          <div className="panel-head">
            <h2 className="panel-title">Candidate JSON Payload</h2>
            <span className="badge">trialproof-run-v1</span>
          </div>
          <div className="panel-body">
            <textarea
              className="textarea"
              rows={22}
              value={rawJson}
              onChange={(e) => setRawJson(e.target.value)}
              spellCheck={false}
              style={{ width: "100%" }}
              aria-label="trialproof-run-v1 JSON input"
            />
          </div>
        </div>

        <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
          <div className="panel">
            <div className="panel-head">
              <h2 className="panel-title">Validation Report</h2>
              {result.valid ? (
                <span className="badge badge-promoted">VALID RECORD</span>
              ) : (
                <span className="badge badge-tv">
                  INVALID ({result.errors.length} errors)
                </span>
              )}
            </div>
            <div className="panel-body" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
              <div className="two-col" style={{ gap: 10 }}>
                <div className="callout">
                  <div className="kpi-label">Recomputed Δ</div>
                  <div className="mono tnum" style={{ fontSize: 18, fontWeight: 800 }}>
                    {fmtSigned(result.computed.deltaPts)} pts
                  </div>
                </div>
                <div className="callout">
                  <div className="kpi-label">Recomputed ERR</div>
                  <div className="mono tnum" style={{ fontSize: 18, fontWeight: 800 }}>
                    {fmtPct(result.computed.err, 1)}
                  </div>
                </div>
                <div className="callout">
                  <div className="kpi-label">Malleability (Δ/TV)</div>
                  <div className="mono tnum" style={{ fontSize: 18, fontWeight: 800 }}>
                    {fmtNum(result.computed.malleabilityPerTv, 1)}
                  </div>
                </div>
                <div className="callout">
                  <div className="kpi-label">Grade · Verdict</div>
                  <div className="mono" style={{ fontSize: 16, fontWeight: 800 }}>
                    {result.computed.grade ?? "—"} · {result.computed.verdict}
                  </div>
                </div>
              </div>

              <div style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
                <span
                  className={`badge ${
                    result.computed.klPass === true
                      ? "badge-promoted"
                      : result.computed.klPass === false
                        ? "badge-kl"
                        : ""
                  }`}
                >
                  KL Gate ≤ {KL_GATE_MAX}:{" "}
                  {result.computed.klPass === true
                    ? "PASS"
                    : result.computed.klPass === false
                      ? "VETO"
                      : "N/A"}
                </span>
                <span
                  className={`badge ${
                    result.computed.tvPass === true
                      ? "badge-promoted"
                      : result.computed.tvPass === false
                        ? "badge-tv"
                        : ""
                  }`}
                >
                  TV Gate ≤ {TV_GATE_MAX}:{" "}
                  {result.computed.tvPass === true
                    ? "PASS"
                    : result.computed.tvPass === false
                      ? "VETO"
                      : "N/A"}
                </span>
                <span className="badge">
                  Pinsker √(KL/2): {fmtNum(result.computed.pinskerBound, 4)}
                </span>
              </div>

              {result.errors.length > 0 && (
                <div className="callout bad">
                  <div className="mono" style={{ fontWeight: 700, marginBottom: 6 }}>
                    Errors (must fix)
                  </div>
                  <ul style={{ margin: 0, paddingLeft: 18, fontSize: 12.5 }}>
                    {result.errors.map((err, i) => (
                      <li key={i}>
                        <code>{err.field}</code>: {err.message}
                      </li>
                    ))}
                  </ul>
                </div>
              )}

              {result.warnings.length > 0 && (
                <div className="callout warn">
                  <div className="mono" style={{ fontWeight: 700, marginBottom: 6 }}>
                    Warnings
                  </div>
                  <ul style={{ margin: 0, paddingLeft: 18, fontSize: 12.5 }}>
                    {result.warnings.map((w, i) => (
                      <li key={i}>
                        <code>{w.field}</code>: {w.message}
                      </li>
                    ))}
                  </ul>
                </div>
              )}

              {result.valid && result.warnings.length === 0 && (
                <div className="callout ok" style={{ fontSize: 13 }}>
                  All schema, derived-axis, Pinsker, HTTPS URL, and gate checks
                  passed cleanly.
                </div>
              )}
            </div>
          </div>

          <div className="panel">
            <div className="panel-head">
              <h2 className="panel-title">CLI Verification &amp; Submission</h2>
            </div>
            <div className="panel-body">
              <pre className="code-block">{`# 1. Validate your run JSON fail-closed with the Rust CLI
cargo run -- validate runs/suite-v1 --strict

# 2. Rebuild the zero-CDN site & verify byte-exact docs/
cargo run -- build-site --runs runs/suite-v1 \\
  --out docs --suite suites/suite-v1-launch.json
cargo run -- doctor

# 3. Preview matrix coverage
cargo run -- matrix --suite suites/suite-v1-launch.json \\
  --runs runs/suite-v1`}</pre>
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
