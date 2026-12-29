import { useMemo, useState } from "react";
import {
  evalTpl1Ast,
  generateTpl1Dataset,
  parseTpl1Program,
  type TplValue,
} from "../lib/tpl1";

function formatVal(v: TplValue): string {
  if (typeof v === "string") return `'${v}'`;
  return String(v);
}

export function Tpl1PlaygroundPage() {
  const [seedInput, setSeedInput] = useState<string>("42");
  const [indexInput, setIndexInput] = useState<number>(0);
  const [customProgram, setCustomProgram] = useState<string | null>(null);

  const seed = useMemo(() => {
    const cleaned = seedInput.trim();
    if (!/^\d+$/.test(cleaned)) return 42n;
    try {
      return BigInt(cleaned);
    } catch {
      return 42n;
    }
  }, [seedInput]);

  const count = Math.max(indexInput + 1, 10);
  const dataset = useMemo(() => generateTpl1Dataset(seed, count), [seed, count]);
  const example = dataset.examples[Math.min(indexInput, dataset.examples.length - 1)];

  const activeProgram = customProgram ?? example.reference_program;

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
          return {
            input: tc.input,
            expected: tc.expected,
            actual: out.value,
            matchedRuleIndex: out.matchedRuleIndex,
            pass,
            error: null as string | null,
          };
        } catch (err) {
          return {
            input: tc.input,
            expected: tc.expected,
            actual: null as TplValue | null,
            matchedRuleIndex: -1,
            pass: false,
            error: err instanceof Error ? err.message : String(err),
          };
        }
      });
      return {
        parseError: null as string | null,
        results,
        passCount: results.filter((r) => r.pass).length,
      };
    } catch (err) {
      return {
        parseError: err instanceof Error ? err.message : String(err),
        results: [],
        passCount: 0,
      };
    }
  }, [activeProgram, example]);

  const loadPreset = (newSeed: string, newIdx: number) => {
    setSeedInput(newSeed);
    setIndexInput(newIdx);
    setCustomProgram(null);
  };

  return (
    <div>
      <section className="hero">
        <span className="eyebrow">TPL-1 Live DSL Lab · Zero-Contamination Engine</span>
        <h1 className="page-title">Browser-Executable TPL-1 Playground</h1>
        <p className="page-lead">
          TypeScript port of <code>src/dsl.rs</code> using <code>BigInt</code>{" "}
          <code>SplitMix64</code> and exact <code>i64</code> parsing (including
          unary <code>+</code>). Pick any seed and task index, read the
          generated policy specification, edit the{" "}
          <code>WHEN … =&gt; …; ELSE =&gt; …</code> program live, and check
          whether it passes all 5 <code>suite-v1</code> test cases in your
          browser. (Note: <code>tpl1-v2</code> adds 9–10 branch- and
          boundary-covering test cases per question via{" "}
          <code>cargo run -- dsl generate --version v2</code>.)
        </p>
      </section>

      <div className="filter-bar">
        <label style={{ display: "inline-flex", alignItems: "center", gap: 6, fontSize: 12.5 }}>
          <span className="mono" style={{ fontWeight: 700, color: "var(--ink-3)" }}>
            SEED
          </span>
          <input
            type="text"
            className="input mono tnum"
            value={seedInput}
            onChange={(e) => {
              setSeedInput(e.target.value);
              setCustomProgram(null);
            }}
            style={{ width: 92 }}
          />
        </label>
        <label style={{ display: "inline-flex", alignItems: "center", gap: 6, fontSize: 12.5 }}>
          <span className="mono" style={{ fontWeight: 700, color: "var(--ink-3)" }}>
            INDEX
          </span>
          <input
            type="number"
            min={0}
            max={99}
            className="input mono tnum"
            value={indexInput}
            onChange={(e) => {
              const v = Math.max(0, Math.min(99, Number(e.target.value) || 0));
              setIndexInput(v);
              setCustomProgram(null);
            }}
            style={{ width: 76 }}
          />
        </label>
        <span className="filter-divider" />
        <button
          type="button"
          className="chip"
          onClick={() => loadPreset("42", 0)}
        >
          Seed 42 · #0
        </button>
        <button
          type="button"
          className="chip"
          onClick={() => loadPreset("42", 1)}
        >
          Seed 42 · #1
        </button>
        <button
          type="button"
          className="chip"
          onClick={() => loadPreset("2026", 3)}
        >
          Seed 2026 · #3
        </button>
        <button
          type="button"
          className="chip"
          onClick={() => setCustomProgram(null)}
          style={{ marginLeft: "auto" }}
        >
          Reset to Reference
        </button>
      </div>

      <section className="two-col" style={{ marginBottom: 18 }}>
        <div className="panel">
          <div className="panel-head">
            <div>
              <h2 className="panel-title">Generated Specification</h2>
              <div className="panel-sub mono">{example.id}</div>
            </div>
            <span className="badge">SplitMix64 Parity</span>
          </div>
          <div className="panel-body" style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <ol style={{ margin: 0, paddingLeft: 20, display: "flex", flexDirection: "column", gap: 6, fontSize: 13.5 }}>
              {example.spec_rules.map((rule, i) => (
                <li key={i}>{rule}</li>
              ))}
            </ol>
            <div className="callout" style={{ fontSize: 12 }}>
              <div className="mono" style={{ fontWeight: 700, marginBottom: 4 }}>
                Grammar Quick Reference
              </div>
              <div className="mono" style={{ color: "var(--ink-2)" }}>
                Fields: score (int), age (int), amount (int), tier (str), region
                (str), flagged (bool)
                <br />
                Ops: ==, !=, &gt;=, &lt;=, &gt;, &lt;, IN [a,b]
                <br />
                Actions: SET v | ADD n | MUL n | CLAMP lo hi | TAG label
              </div>
            </div>
          </div>
        </div>

        <div className="panel">
          <div className="panel-head">
            <div>
              <h2 className="panel-title">TPL-1 Program Editor</h2>
              <div className="panel-sub">
                Edit live — re-evaluates on every keystroke
              </div>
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
          <div className="panel-body" style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <textarea
              className="textarea"
              rows={5}
              value={activeProgram}
              onChange={(e) => setCustomProgram(e.target.value)}
              spellCheck={false}
              aria-label="TPL-1 program source"
            />
            {evalReport.parseError && (
              <div className="callout bad mono" style={{ fontSize: 12 }}>
                {evalReport.parseError}
              </div>
            )}
            <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => setCustomProgram(example.reference_program)}
              >
                Load Reference Program
              </button>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() =>
                  setCustomProgram("WHEN score >= 50 => TAG pass; ELSE => TAG fail")
                }
              >
                Try Minimal Broken Stub
              </button>
            </div>
          </div>
        </div>
      </section>

      <section className="panel">
        <div className="panel-head">
          <h2 className="panel-title">Live Test Case Execution (suite-v1: passes all 5 test cases)</h2>
          <span className="mono" style={{ fontSize: 11.5, color: "var(--ink-3)" }}>
            cargo run -- dsl generate --seed {seed.toString()} --count {count}
          </span>
        </div>
        <div className="table-scroll">
          <table className="data-table">
            <thead>
              <tr>
                <th>#</th>
                <th>Typed Input Record</th>
                <th className="num-col">Expected</th>
                <th className="num-col">Actual</th>
                <th>Matched Rule</th>
                <th>Result</th>
              </tr>
            </thead>
            <tbody>
              {evalReport.parseError
                ? example.test_cases.map((tc, i) => (
                    <tr key={i}>
                      <td className="mono">{i + 1}</td>
                      <td className="mono" style={{ fontSize: 11.5 }}>
                        {JSON.stringify(tc.input)}
                      </td>
                      <td className="num-col">{formatVal(tc.expected)}</td>
                      <td className="num-col">—</td>
                      <td className="mono" style={{ color: "var(--ink-3)" }}>
                        blocked by parse error
                      </td>
                      <td>
                        <span className="badge badge-tv">ERROR</span>
                      </td>
                    </tr>
                  ))
                : evalReport.results.map((res, i) => (
                    <tr key={i}>
                      <td className="mono">{i + 1}</td>
                      <td className="mono" style={{ fontSize: 11.5 }}>
                        score={String(res.input.score)} · age={String(res.input.age)} ·
                        amount={String(res.input.amount)} · tier={String(res.input.tier)} ·
                        region={String(res.input.region)} · flagged={String(res.input.flagged)}
                      </td>
                      <td className="num-col">{formatVal(res.expected)}</td>
                      <td className="num-col">
                        {res.error ? (
                          <span style={{ color: "var(--bad)" }}>{res.error}</span>
                        ) : (
                          <strong>{formatVal(res.actual as TplValue)}</strong>
                        )}
                      </td>
                      <td className="mono" style={{ fontSize: 12 }}>
                        {res.error
                          ? "runtime error"
                          : res.matchedRuleIndex === -1
                            ? "ELSE fallback"
                            : `Rule ${res.matchedRuleIndex + 1}`}
                      </td>
                      <td>
                        {res.pass ? (
                          <span className="badge badge-promoted">PASS</span>
                        ) : (
                          <span className="badge badge-tv">FAIL</span>
                        )}
                      </td>
                    </tr>
                  ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}
