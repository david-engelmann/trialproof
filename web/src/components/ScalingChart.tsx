import { useMemo, useState } from "react";
import { fmtNum, fmtPct, modelToSlug, shortModelName, SPEC_BY_MODEL } from "../lib/data";
import { getGateVerdict } from "../lib/picker";
import type { EnrichedRecord } from "../lib/types";

interface ScalingChartProps {
  records: EnrichedRecord[];
  onSelectModel: (slug: string) => void;
}

const W = 600;
const H = 370;
const PAD = { top: 28, right: 24, bottom: 48, left: 58 };
const PLOT_W = W - PAD.left - PAD.right;
const PLOT_H = H - PAD.top - PAD.bottom;

export function ScalingChart({ records, onSelectModel }: ScalingChartProps) {
  const [hovered, setHovered] = useState<{
    entry: EnrichedRecord;
    px: number;
    py: number;
  } | null>(null);

  const pts = useMemo(() => {
    return records
      .filter((er) => er.record.task === "tpl1_novel_dsl")
      .map((er) => {
        const spec = SPEC_BY_MODEL.get(er.record.model.toLowerCase());
        const paramsB = er.record.params_b ?? spec?.params_b ?? null;
        return paramsB != null && paramsB > 0 ? { er, paramsB } : null;
      })
      .filter((x): x is { er: EnrichedRecord; paramsB: number } => x !== null);
  }, [records]);

  const minLog = Math.log10(0.45);
  const maxLog = Math.log10(34);
  const minErr = -0.32;
  const maxErr = 1.08;

  const xScale = (paramsB: number) =>
    PAD.left + ((Math.log10(paramsB) - minLog) / (maxLog - minLog)) * PLOT_W;
  const yScale = (err: number) =>
    PAD.top + PLOT_H - ((err - minErr) / (maxErr - minErr)) * PLOT_H;

  const paramTicks = [0.6, 1.7, 3, 4, 8, 12, 20, 26];
  const errTicks = [-0.25, 0, 0.25, 0.5, 0.75, 1.0];

  const colorFor = (er: EnrichedRecord) => {
    const v = getGateVerdict(er.record).kind;
    if (er.on_pareto_frontier) return "var(--accent)";
    if (v === "promoted") return "var(--ok)";
    if (v === "kl_veto" || v === "gate_veto") return "var(--warn)";
    if (v === "tv_veto" || v === "rejected") return "var(--bad)";
    return "var(--ink-3)";
  };

  return (
    <div className="chart-wrap">
      <svg
        viewBox={`0 0 ${W} ${H}`}
        className="chart-svg"
        role="img"
        aria-label="Scaling curve plotting log parameter count vs Error Reduction Ratio on tpl1_novel_dsl"
      >
        {paramTicks.map((p) => (
          <line
            key={`gx-${p}`}
            x1={xScale(p)}
            x2={xScale(p)}
            y1={PAD.top}
            y2={PAD.top + PLOT_H}
            stroke="var(--chart-grid)"
          />
        ))}
        {errTicks.map((e) => (
          <line
            key={`gy-${e}`}
            x1={PAD.left}
            x2={PAD.left + PLOT_W}
            y1={yScale(e)}
            y2={yScale(e)}
            stroke={e === 0 ? "var(--chart-axis)" : "var(--chart-grid)"}
            strokeWidth={e === 0 ? 1.2 : 1}
          />
        ))}

        {/* Axes */}
        <line
          x1={PAD.left}
          x2={PAD.left + PLOT_W}
          y1={PAD.top + PLOT_H}
          y2={PAD.top + PLOT_H}
          stroke="var(--chart-axis)"
        />
        <line
          x1={PAD.left}
          x2={PAD.left}
          y1={PAD.top}
          y2={PAD.top + PLOT_H}
          stroke="var(--chart-axis)"
        />

        {paramTicks.map((p) => (
          <text
            key={`tx-${p}`}
            x={xScale(p)}
            y={PAD.top + PLOT_H + 16}
            textAnchor="middle"
            fill="var(--ink-3)"
            fontSize="10"
            fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {p}B
          </text>
        ))}
        {errTicks.map((e) => (
          <text
            key={`ty-${e}`}
            x={PAD.left - 8}
            y={yScale(e) + 3.5}
            textAnchor="end"
            fill="var(--ink-3)"
            fontSize="10"
            fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {`${Math.round(e * 100)}%`}
          </text>
        ))}

        <text
          x={PAD.left + PLOT_W / 2}
          y={H - 10}
          textAnchor="middle"
          fill="var(--ink-2)"
          fontSize="11"
          fontWeight="600"
        >
          Checkpoint Parameters (log scale, tpl1_novel_dsl)
        </text>
        <text
          x={15}
          y={PAD.top + PLOT_H / 2}
          textAnchor="middle"
          fill="var(--ink-2)"
          fontSize="11"
          fontWeight="600"
          transform={`rotate(-90 15 ${PAD.top + PLOT_H / 2})`}
        >
          Error Reduction Ratio (ERR)
        </text>

        {pts.map(({ er, paramsB }, idx) => {
          // Slight deterministic jitter for overlapping params_b values
          const jitter = ((idx % 5) - 2) * 2.2;
          const cx = xScale(paramsB) + jitter;
          const cy = yScale(er.record.error_reduction_ratio);
          const isHovered = hovered?.entry.id === er.id;
          return (
            <circle
              key={er.id}
              className="chart-point"
              cx={cx}
              cy={cy}
              r={er.on_pareto_frontier ? 7.5 : isHovered ? 7 : 5.5}
              fill={colorFor(er)}
              stroke="var(--surface)"
              strokeWidth={isHovered ? 2.2 : 1.4}
              onMouseEnter={() =>
                setHovered({
                  entry: er,
                  px: (cx / W) * 100,
                  py: (cy / H) * 100,
                })
              }
              onMouseLeave={() => setHovered(null)}
              onClick={() => onSelectModel(modelToSlug(er.record.model))}
            />
          );
        })}
      </svg>

      {hovered && (
        <div
          className="chart-tooltip tnum"
          style={{
            left: hovered.px > 58 ? undefined : `${Math.min(hovered.px + 3, 60)}%`,
            right: hovered.px > 58 ? `${Math.min(100 - hovered.px + 3, 55)}%` : undefined,
            top: `${Math.max(hovered.py - 12, 2)}%`,
          }}
        >
          <div style={{ fontWeight: 700, marginBottom: 3 }}>
            {shortModelName(hovered.entry.record.model)}
          </div>
          <div style={{ color: "#94a3b8", fontSize: 11, marginBottom: 5 }}>
            {hovered.entry.record.params_b ?? "?"}B ·{" "}
            {hovered.entry.record.region ?? "—"} ·{" "}
            {hovered.entry.record.track ?? "—"}
          </div>
          <div>
            ERR:{" "}
            <strong>
              {fmtPct(hovered.entry.record.error_reduction_ratio, 1)}
            </strong>{" "}
            ({fmtPct(hovered.entry.record.base_accuracy, 1)} →{" "}
            {fmtPct(hovered.entry.record.cand_accuracy, 1)})
          </div>
          <div>
            Δ/TV:{" "}
            <strong>{fmtNum(hovered.entry.record.malleability_per_tv, 1)}</strong>{" "}
            · TV: <strong>{fmtNum(hovered.entry.record.tv_vs_base, 4)}</strong>
          </div>
          <div style={{ color: "#38bdf8", fontSize: 10.5, marginTop: 4 }}>
            Click to inspect model profile →
          </div>
        </div>
      )}

      <div className="chart-legend">
        <span className="legend-item">
          Only <code>tpl1_novel_dsl</code> runs plotted (paired Base → Post-RL
          ERR, n=500).
        </span>
      </div>
    </div>
  );
}
