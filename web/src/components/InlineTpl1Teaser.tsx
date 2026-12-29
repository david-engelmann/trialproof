import { useMemo, useState } from "react";
import {
  evalTpl1Ast,
  generateTpl1Dataset,
  parseTpl1Program,
  type TplValue,
} from "../lib/tpl1";

interface InlineTpl1TeaserProps {
  navigate: (to: string) => void;
}

const PRESETS = [
  { label: "Seed 42 · #0", seed: 42n, idx: 0 },
  { label: "Seed 42 · #1", seed: 42n, idx: 1 },
  { label: "Seed 2026 · #3", seed: 2026n, idx: 3 },
];

function fmtVal(v: TplValue): string {
  return typeof v === "string" ? `'${v}'` : String(v);
}

export function InlineTpl1Teaser({ navigate }: InlineTpl1TeaserProps) {
  const [presetIdx, setPresetIdx] = useState(0);
  const [customProg, setCustomProg] = useState<string | null>(null);
  const preset = PRESETS[presetIdx];

  const example = useMemo(() => {
    const ds = generateTpl1Dataset(preset.seed, Math.max(preset.idx + 1, 5));
    return ds.examples[preset.idx];
  }, [preset]);

  const activeProgram = customProg ?? example.reference_program;

  const evalReport = useMemo(() => {
    try {
      const ast = parseTpl1Program(activeProgram);
      const results = example.test_cases.map((tc) => {
        try {
          const out = evalTpl1Ast(ast, tc.input);
          const isInt = (v: TplValue) =>
            (typeof v === "number" && Number.isInteger(v)) || typeof v === "bigint";
          const pass =
            isInt(out.value) && isInt(tc.expected)
              ? BigInt(out.value) === BigInt(tc.expected)
              : typeof out.value === typeof tc.expected && out.value === tc.expected;
          return { input: tc.input, expected: tc.expected, actual: out.value, pass, error: null as string | null };
        } catch (err) {
          return {
            input: tc.input,
            expected: tc.expected,
            actual: null as TplValue | null,
            pass: false,
            error: err instanceof Error ? err.message : String(err),
          };
        }
      });
      return { parseError: null as string | null, results, passCount: results.filter((r) => r.pass).length };
    } catch (err) {
      return {
        parseError: err instanceof Error ? err.message : String(err),
        results: [],
        passCount: 0,
      };
    }
  }, [activeProgram, example]);

  return (
    <section className="panel" aria-label="Inline Live TPL-1 Playground">
      <div className="panel-head">
        <div>
          <h2 className="panel-title">Live TPL-1 Rule Verifier</h2>
          <div className="panel-sub">
            Zero-contamination DSL port of <code>src/dsl.rs</code> (<code>BigInt</code> SplitMix64 parity) · Edit and evaluate directly in your browser
          </div>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
          <div className="chip-group">
            {PRESETS.map((p, i) => (
              <button
                key={p.label}
                type="button"
                className={`chip${i === presetIdx ? " active" : ""}`}
                onClick={() => {
                  setPresetIdx(i);
                  setCustomProg(null);
                }}
              >
                {p.label}
              </button>
            ))}
          </div>
          {evalReport.parseError ? (
            <span className="badge badge-tv">Syntax Error</span>
          ) : evalReport.passCount === example.test_cases.length ? (
            <span className="badge badge-promoted">
              {evalReport.passCount}/{example.test_cases.length} PASS
            </span>
          ) : (
            <span className="badge badge-kl">
              {evalReport.passCount}/{example.test_cases.length} PASS
            </span>
          )}
        </div>
      </div>

      <div className="panel-body">
        <div className="teaser-grid">
          <div style={{ display: "flex", flexDirection: "column", gap: 10, minWidth: 0 }}>
            <div className="mono" style={{ fontSize: 10.5, fontWeight: 700, color: "var(--ink-3)", textTransform: "uppercase", letterSpacing: "0.06em" }}>
              Program ({example.id})
            </div>
            <textarea
              className="textarea"
              rows={4}
              value={activeProgram}
              onChange={(e) => setCustomProg(e.target.value)}
              spellCheck={false}
              aria-label="Live TPL-1 program"
            />
            {evalReport.parseError && (
              <div className="callout bad mono" style={{ fontSize: 11.5 }}>
                {evalReport.parseError}
              </div>
            )}
            <div style={{ display: "flex", flexWrap: "wrap", gap: 8, alignItems: "center", marginTop: "auto" }}>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => setCustomProg("WHEN score >= 50 => TAG pass; ELSE => TAG fail")}
              >
                Break Program
              </button>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => setCustomProg(null)}
              >
                Reset Reference
              </button>
              <a
                href="/tpl1"
                className="btn btn-sm btn-primary"
                style={{ marginLeft: "auto" }}
                onClick={(e) => {
                  e.preventDefault();
                  navigate("/tpl1");
                }}
              >
                Open full TPL-1 Lab →
              </a>
            </div>
          </div>

          <div style={{ display: "flex", flexDirection: "column", gap: 8, minWidth: 0 }}>
            <div className="mono" style={{ fontSize: 10.5, fontWeight: 700, color: "var(--ink-3)", textTransform: "uppercase", letterSpacing: "0.06em" }}>
              suite-v1 Test Cases (must pass all 5)
            </div>
            <div className="teaser-tests">
              {example.test_cases.map((tc, i) => {
                const res = evalReport.results[i];
                const ok = !evalReport.parseError && res?.pass;
                return (
                  <div key={i} className="teaser-test-row">
                    <span style={{ color: "var(--ink-3)" }}>#{i + 1}</span>
                    <span className="teaser-test-in">
                      score={String(tc.input.score)} tier={String(tc.input.tier)} flag={String(tc.input.flagged)}
                    </span>
                    <span className="teaser-test-exp" style={{ color: "var(--ink-3)" }}>
                      exp {fmtVal(tc.expected)}
                    </span>
                    <span className={ok ? "badge badge-promoted" : "badge badge-tv"}>
                      {evalReport.parseError ? "ERR" : ok ? "PASS" : "FAIL"}
                    </span>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
