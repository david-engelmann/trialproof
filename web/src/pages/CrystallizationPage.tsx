import {
  CRYSTALLIZATION_GAPS,
  fmtNum,
  fmtPct,
  fmtSigned,
  modelToSlug,
  RECORD_BY_ID,
  shortModelName,
} from "../lib/data";

interface CrystallizationPageProps {
  navigate: (to: string) => void;
}

const ORDERED_FAMILIES = [
  "google/gemma-4-e4b",
  "swiss-ai/apertus-8b-2509",
  "huggingfacetb/smollm3-3b",
  "google/gemma-4-12b",
  "qwen/qwen3.5-4b",
  "qwen/qwen3.5-9b",
  "thinkingmachines/inkling-2-mini",
];

function classifyRegime(gap: number, baseErr: number, instErr: number): {
  label: string;
  cls: string;
} {
  if (gap < -0.05) return { label: "Scaffolded Instruct", cls: "badge badge-promoted" };
  if (gap > 0.05) return { label: "Crystallized Instruct", cls: "badge badge-tv" };
  if (baseErr >= 0.99 && instErr >= 0.99)
    return { label: "Dual Saturation (100%)", cls: "badge badge-pareto" };
  return { label: "Dual Floor (0%)", cls: "badge" };
}

export function CrystallizationPage({ navigate }: CrystallizationPageProps) {
  const orderedGaps = ORDERED_FAMILIES.map((f) =>
    CRYSTALLIZATION_GAPS.find((g) => g.model_family === f)
  ).filter((g): g is NonNullable<typeof g> => g != null);

  const qwenLadder = [
    { label: "Qwen3-0.6B", id: "qwen3-0.6b_tpl1_novel_dsl_standard-v1" },
    { label: "Qwen3-1.7B", id: "qwen3-1.7b_tpl1_novel_dsl_standard-v1" },
    { label: "Qwen3.5-4B-Base", id: "qwen3.5-4b-base_tpl1_novel_dsl_standard-v1" },
    { label: "Qwen3.5-4B", id: "qwen3.5-4b_tpl1_novel_dsl_standard-v1" },
    { label: "Qwen3-8B (std)", id: "qwen3-8b_tpl1_novel_dsl_standard-v1" },
    { label: "Qwen3-8B (open-v1)", id: "qwen3-8b-klguard_tpl1_novel_dsl_open-v1" },
    { label: "Qwen3.5-9B-Base", id: "qwen3.5-9b-base_tpl1_novel_dsl_standard-v1" },
    { label: "Qwen3.5-9B", id: "qwen3.5-9b_tpl1_novel_dsl_standard-v1" },
  ]
    .map((x) => ({ label: x.label, entry: RECORD_BY_ID.get(x.id) }))
    .filter((x): x is { label: string; entry: NonNullable<typeof x.entry> } => x.entry != null);

  const gemmaLadder = [
    { label: "gemma-4-E4B (base)", id: "gemma-4-e4b_tpl1_novel_dsl_standard-v1" },
    { label: "gemma-4-E4B-it (std)", id: "gemma-4-e4b-it_tpl1_novel_dsl_standard-v1" },
    { label: "gemma-4-E4B-it (open-v1)", id: "gemma-4-e4b-it-klguard_tpl1_novel_dsl_open-v1" },
    { label: "gemma-4-12B (base)", id: "gemma-4-12b_tpl1_novel_dsl_standard-v1" },
    { label: "gemma-4-12B (open-v1)", id: "gemma-4-12b-klguard_tpl1_novel_dsl_open-v1" },
    { label: "gemma-4-12B-it (std)", id: "gemma-4-12b-it_tpl1_novel_dsl_standard-v1" },
    { label: "gemma-4-12B-it (open-v1)", id: "gemma-4-12b-it-klguard_tpl1_novel_dsl_open-v1" },
  ]
    .map((x) => ({ label: x.label, entry: RECORD_BY_ID.get(x.id) }))
    .filter((x): x is { label: string; entry: NonNullable<typeof x.entry> } => x.entry != null);

  // SVG paired bar chart dimensions
  const chartW = 920;
  const chartH = 290;
  const padL = 56;
  const padR = 56;
  const padT = 28;
  const padB = 64;
  const plotW = chartW - padL - padR;
  const plotH = chartH - padT - padB;
  const groupW = plotW / Math.max(1, orderedGaps.length);

  return (
    <div>
      <section className="hero">
        <span className="eyebrow">Crystallization Gap &amp; Scaling Lab</span>
        <h1 className="page-title">Base vs. Instruct Plasticity Comparison</h1>
        <p className="page-lead">
          <code>Crystallization Gap = ERR(Base) − ERR(Instruct)</code> on
          identical zero-contamination <code>tpl1_novel_dsl</code> tasks (
          <code>n=500</code>). Negative values mean post-training scaffolded
          stronger RL plasticity; positive values mean instruction tuning
          crystallized weights and resisted adaptation.
        </p>
      </section>

      <section className="panel" style={{ marginBottom: 22 }}>
        <div className="panel-head">
          <div>
            <h2 className="panel-title">Paired ERR Across All 7 Matched Families</h2>
            <div className="panel-sub">
              Pre-RL Base (slate) vs. Post-trained Instruct (cobalt/emerald)
            </div>
          </div>
          <div className="chart-legend" style={{ marginTop: 0 }}>
            <span className="legend-item">
              <span className="legend-dot" style={{ background: "var(--ink-3)" }} />
              Base ERR
            </span>
            <span className="legend-item">
              <span className="legend-dot" style={{ background: "var(--accent)" }} />
              Instruct ERR
            </span>
          </div>
        </div>
        <div className="panel-body">
          <div className="table-scroll">
            <svg
              viewBox={`0 0 ${chartW} ${chartH}`}
              className="chart-svg"
              style={{ minWidth: 640 }}
              role="img"
              aria-label="Bar chart comparing Base vs Instruct Error Reduction Ratio across 7 model families"
            >
              {[0, 0.25, 0.5, 0.75, 1.0].map((v) => {
                const y = padT + plotH * (1 - v);
                return (
                  <g key={v}>
                    <line
                      x1={padL}
                      x2={padL + plotW}
                      y1={y}
                      y2={y}
                      stroke={v === 0 ? "var(--chart-axis)" : "var(--chart-grid)"}
                    />
                    <text
                      x={padL - 8}
                      y={y + 4}
                      textAnchor="end"
                      fill="var(--ink-3)"
                      fontSize="10"
                      fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
                    >
                      {Math.round(v * 100)}%
                    </text>
                  </g>
                );
              })}

              {orderedGaps.map((g, idx) => {
                const gx = padL + idx * groupW;
                const barW = Math.min(34, groupW * 0.3);
                const center = gx + groupW / 2;
                const bH = Math.max(2, Math.max(0, g.base_err) * plotH);
                const iH = Math.max(2, Math.max(0, g.instruct_err) * plotH);
                const shortFam = g.model_family.split("/").pop() ?? g.model_family;
                return (
                  <g key={g.model_family}>
                    <rect
                      x={center - barW - 3}
                      y={padT + plotH - bH}
                      width={barW}
                      height={bH}
                      rx="3"
                      fill="var(--ink-3)"
                      opacity="0.72"
                    />
                    <rect
                      x={center + 3}
                      y={padT + plotH - iH}
                      width={barW}
                      height={iH}
                      rx="3"
                      fill="var(--accent)"
                    />
                    <text
                      x={center - barW / 2 - 3}
                      y={padT + plotH - bH - 5}
                      textAnchor="middle"
                      fill="var(--ink-2)"
                      fontSize="9.5"
                      fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
                    >
                      {Math.round(g.base_err * 100)}%
                    </text>
                    <text
                      x={center + barW / 2 + 3}
                      y={padT + plotH - iH - 5}
                      textAnchor="middle"
                      fill="var(--accent)"
                      fontSize="9.5"
                      fontWeight="700"
                      fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
                    >
                      {Math.round(g.instruct_err * 100)}%
                    </text>
                    <text
                      x={center}
                      y={padT + plotH + 18}
                      textAnchor="middle"
                      fill="var(--ink)"
                      fontSize="10.5"
                      fontWeight="700"
                    >
                      {shortFam}
                    </text>
                    <text
                      x={center}
                      y={padT + plotH + 34}
                      textAnchor="middle"
                      fill={
                        g.crystallization_gap < -0.05
                          ? "var(--ok)"
                          : g.crystallization_gap > 0.05
                            ? "var(--bad)"
                            : "var(--ink-3)"
                      }
                      fontSize="10"
                      fontWeight="700"
                      fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
                    >
                      gap {fmtSigned(g.crystallization_gap * 100, 1)}%
                    </text>
                  </g>
                );
              })}
            </svg>
          </div>
        </div>
      </section>

      <section className="gap-grid" style={{ marginBottom: 26 }}>
        {orderedGaps.map((g) => {
          const baseRun = RECORD_BY_ID.get(g.base_run_id);
          const instRun = RECORD_BY_ID.get(g.instruct_run_id);
          const reg = classifyRegime(g.crystallization_gap, g.base_err, g.instruct_err);
          return (
            <article key={g.model_family} className="finding-card">
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                <h3 className="finding-title mono">{g.model_family}</h3>
                <span className={reg.cls}>{reg.label}</span>
              </div>
              <div className="two-col" style={{ gap: 10, fontSize: 12.5 }}>
                <div className="callout">
                  <div className="mono" style={{ fontSize: 10.5, color: "var(--ink-3)" }}>
                    BASE
                  </div>
                  {baseRun ? (
                    <a
                      href={`/models/${modelToSlug(baseRun.record.model)}`}
                      style={{ fontWeight: 700 }}
                      onClick={(e) => {
                        e.preventDefault();
                        navigate(`/models/${modelToSlug(baseRun.record.model)}`);
                      }}
                    >
                      {shortModelName(baseRun.record.model)}
                    </a>
                  ) : (
                    "—"
                  )}
                  <div className="tnum" style={{ marginTop: 4 }}>
                    ERR <strong>{fmtPct(g.base_err, 1)}</strong>
                    {baseRun ? ` · Δ/TV ${fmtNum(baseRun.record.malleability_per_tv, 1)}` : ""}
                  </div>
                </div>
                <div className="callout">
                  <div className="mono" style={{ fontSize: 10.5, color: "var(--ink-3)" }}>
                    INSTRUCT
                  </div>
                  {instRun ? (
                    <a
                      href={`/models/${modelToSlug(instRun.record.model)}`}
                      style={{ fontWeight: 700 }}
                      onClick={(e) => {
                        e.preventDefault();
                        navigate(`/models/${modelToSlug(instRun.record.model)}`);
                      }}
                    >
                      {shortModelName(instRun.record.model)}
                    </a>
                  ) : (
                    "—"
                  )}
                  <div className="tnum" style={{ marginTop: 4 }}>
                    ERR <strong>{fmtPct(g.instruct_err, 1)}</strong>
                    {instRun ? ` · Δ/TV ${fmtNum(instRun.record.malleability_per_tv, 1)}` : ""}
                  </div>
                </div>
              </div>
              <div className="mono tnum" style={{ fontSize: 12, color: "var(--ink-2)" }}>
                Crystallization Gap:{" "}
                <strong
                  className={
                    g.crystallization_gap < -0.05
                      ? "pos"
                      : g.crystallization_gap > 0.05
                        ? "neg"
                        : ""
                  }
                >
                  {fmtSigned(g.crystallization_gap * 100, 1)}%
                </strong>
                {g.model_family === "thinkingmachines/inkling-2-mini" && (
                  <span style={{ color: "var(--warn)", marginLeft: 8 }}>
                    (pre-Harmony tpl1-v1 caveat)
                  </span>
                )}
              </div>
            </article>
          );
        })}
      </section>

      <div className="section-header">
        <h2 className="section-title">Family Scaling Ladders (tpl1_novel_dsl)</h2>
      </div>

      <section className="two-col">
        <div className="panel">
          <div className="panel-head">
            <h3 className="panel-title">Qwen3 / Qwen3.5 Scaling Ladder (0.6B → 9B)</h3>
          </div>
          <div className="table-scroll">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Checkpoint</th>
                  <th className="num-col">Params</th>
                  <th className="num-col">Base → Cand</th>
                  <th className="num-col">ERR</th>
                  <th className="num-col">Δ/TV</th>
                </tr>
              </thead>
              <tbody>
                {qwenLadder.map(({ label, entry }) => (
                  <tr key={entry.id}>
                    <td>
                      <a
                        href={`/models/${modelToSlug(entry.record.model)}`}
                        onClick={(e) => {
                          e.preventDefault();
                          navigate(`/models/${modelToSlug(entry.record.model)}`);
                        }}
                      >
                        {label}
                      </a>
                    </td>
                    <td className="num-col">{entry.record.params_b}B</td>
                    <td className="num-col">
                      {fmtPct(entry.record.base_accuracy, 1)} →{" "}
                      {fmtPct(entry.record.cand_accuracy, 1)}
                    </td>
                    <td className="num-col">
                      {fmtPct(entry.record.error_reduction_ratio, 1)}
                    </td>
                    <td className="num-col">
                      <strong>{fmtNum(entry.record.malleability_per_tv, 1)}</strong>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>

        <div className="panel">
          <div className="panel-head">
            <h3 className="panel-title">Gemma 4 Scaling Ladder (E4B → 12B)</h3>
          </div>
          <div className="table-scroll">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Checkpoint</th>
                  <th className="num-col">Params</th>
                  <th className="num-col">Base → Cand</th>
                  <th className="num-col">ERR</th>
                  <th className="num-col">Δ/TV</th>
                </tr>
              </thead>
              <tbody>
                {gemmaLadder.map(({ label, entry }) => (
                  <tr key={entry.id}>
                    <td>
                      <a
                        href={`/models/${modelToSlug(entry.record.model)}`}
                        onClick={(e) => {
                          e.preventDefault();
                          navigate(`/models/${modelToSlug(entry.record.model)}`);
                        }}
                      >
                        {label}
                      </a>
                    </td>
                    <td className="num-col">{entry.record.params_b}B</td>
                    <td className="num-col">
                      {fmtPct(entry.record.base_accuracy, 1)} →{" "}
                      {fmtPct(entry.record.cand_accuracy, 1)}
                    </td>
                    <td className="num-col">
                      {fmtPct(entry.record.error_reduction_ratio, 1)}
                    </td>
                    <td className="num-col">
                      <strong>{fmtNum(entry.record.malleability_per_tv, 1)}</strong>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>
    </div>
  );
}
