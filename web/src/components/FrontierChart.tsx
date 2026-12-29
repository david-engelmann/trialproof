import { useMemo, useState } from "react";
import { fmtNum, fmtPct, fmtSigned, modelToSlug, shortModelName } from "../lib/data";
import { getGateVerdict, TV_GATE_MAX } from "../lib/picker";
import type { EnrichedRecord } from "../lib/types";

interface FrontierChartProps {
  records: EnrichedRecord[];
  onSelectModel: (slug: string) => void;
}

const W = 600;
const H = 370;
const PAD = { top: 28, right: 24, bottom: 48, left: 58 };
const PLOT_W = W - PAD.left - PAD.right;
const PLOT_H = H - PAD.top - PAD.bottom;

export function FrontierChart({ records, onSelectModel }: FrontierChartProps) {
  const [hovered, setHovered] = useState<{
    entry: EnrichedRecord;
    px: number;
    py: number;
  } | null>(null);

  const pts = useMemo(
    () => records.filter((er) => er.record.tv_vs_base != null),
    [records]
  );

  const { maxTv, minDt, maxDt } = useMemo(() => {
    const tvs = pts.map((p) => p.record.tv_vs_base ?? 0);
    const dts = pts.map((p) => p.record.delta_pts);
    return {
      maxTv: Math.max(0.145, ...tvs.map((v) => v * 1.08)),
      minDt: Math.min(-24, ...dts.map((v) => v - 4)),
      maxDt: Math.max(106, ...dts.map((v) => v + 6)),
    };
  }, [pts]);

  const xScale = (tv: number) => PAD.left + (tv / maxTv) * PLOT_W;
  const yScale = (dt: number) =>
    PAD.top + PLOT_H - ((dt - minDt) / (maxDt - minDt)) * PLOT_H;

  const paretoPts = useMemo(() => {
    return pts
      .filter((p) => p.on_pareto_frontier)
      .sort((a, b) => (a.record.tv_vs_base ?? 0) - (b.record.tv_vs_base ?? 0));
  }, [pts]);

  const tvTicks = [0, 0.03, 0.068, 0.1, 0.14].filter((v) => v <= maxTv + 0.002);
  const dtTicks = [-20, 0, 25, 50, 75, 100].filter(
    (v) => v >= minDt - 1 && v <= maxDt + 1
  );

  const colorFor = (er: EnrichedRecord) => {
    if (er.on_pareto_frontier) return "var(--accent)";
    const v = getGateVerdict(er.record).kind;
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
        aria-label="Malleability Frontier scatter plot of Paired Gain vs TV Drift (256 TPL-1 / 512 SQL anchors)"
      >
        {/* Grid */}
        {tvTicks.map((t) => (
          <line
            key={`gx-${t}`}
            x1={xScale(t)}
            x2={xScale(t)}
            y1={PAD.top}
            y2={PAD.top + PLOT_H}
            stroke={t === TV_GATE_MAX ? "var(--bad)" : "var(--chart-grid)"}
            strokeWidth={t === TV_GATE_MAX ? 1.4 : 1}
            strokeDasharray={t === TV_GATE_MAX ? "4 3" : undefined}
          />
        ))}
        {dtTicks.map((d) => (
          <line
            key={`gy-${d}`}
            x1={PAD.left}
            x2={PAD.left + PLOT_W}
            y1={yScale(d)}
            y2={yScale(d)}
            stroke={d === 0 ? "var(--chart-axis)" : "var(--chart-grid)"}
            strokeWidth={d === 0 ? 1.2 : 1}
          />
        ))}

        {/* TV Gate shade */}
        <rect
          x={xScale(0)}
          y={PAD.top}
          width={Math.max(0, xScale(Math.min(TV_GATE_MAX, maxTv)) - xScale(0))}
          height={Math.max(0, yScale(0) - PAD.top)}
          fill="var(--ok)"
          fillOpacity="0.045"
        />

        {/* TV = 0.068 label */}
        <text
          x={xScale(TV_GATE_MAX) + 4}
          y={PAD.top + 12}
          fill="var(--bad)"
          fontSize="9.5"
          fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
          fontWeight="700"
        >
          TV ≤ 0.068
        </text>

        {/* Pareto polyline */}
        {paretoPts.length >= 2 && (
          <polyline
            fill="none"
            stroke="var(--accent)"
            strokeWidth="1.6"
            strokeDasharray="5 4"
            opacity="0.7"
            points={paretoPts
              .map((p) => `${xScale(p.record.tv_vs_base ?? 0)},${yScale(p.record.delta_pts)}`)
              .join(" ")}
          />
        )}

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

        {/* Tick labels */}
        {tvTicks.map((t) => (
          <text
            key={`tx-${t}`}
            x={xScale(t)}
            y={PAD.top + PLOT_H + 16}
            textAnchor="middle"
            fill={t === TV_GATE_MAX ? "var(--bad)" : "var(--ink-3)"}
            fontSize="10"
            fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {t === TV_GATE_MAX ? "0.068" : t.toFixed(2)}
          </text>
        ))}
        {dtTicks.map((d) => (
          <text
            key={`ty-${d}`}
            x={PAD.left - 8}
            y={yScale(d) + 3.5}
            textAnchor="end"
            fill="var(--ink-3)"
            fontSize="10"
            fontFamily="ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {d > 0 ? `+${d}` : d}
          </text>
        ))}

        {/* Axis titles */}
        <text
          x={PAD.left + PLOT_W / 2}
          y={H - 10}
          textAnchor="middle"
          fill="var(--ink-2)"
          fontSize="11"
          fontWeight="600"
        >
          TV Drift vs. Base (256 TPL-1 / 512 SQL anchors; lower is cleaner)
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
          Paired Gain (pts)
        </text>

        {/* Data points */}
        {pts.map((er) => {
          const tv = er.record.tv_vs_base ?? 0;
          const dt = er.record.delta_pts;
          const cx = xScale(tv);
          const cy = yScale(dt);
          const isHovered = hovered?.entry.id === er.id;
          const r = er.on_pareto_frontier ? 7.5 : isHovered ? 7 : 5.5;
          const col = colorFor(er);
          return (
            <g
              key={er.id}
              className="chart-point"
              onMouseEnter={() =>
                setHovered({
                  entry: er,
                  px: (cx / W) * 100,
                  py: (cy / H) * 100,
                })
              }
              onMouseLeave={() => setHovered(null)}
              onClick={() => onSelectModel(modelToSlug(er.record.model))}
            >
              {er.on_pareto_frontier && (
                <circle
                  cx={cx}
                  cy={cy}
                  r={12}
                  fill="none"
                  stroke="var(--accent)"
                  strokeWidth="1.2"
                  opacity="0.45"
                />
              )}
              <circle
                cx={cx}
                cy={cy}
                r={r}
                fill={col}
                stroke="var(--surface)"
                strokeWidth={isHovered ? 2.2 : 1.4}
              />
            </g>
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
            {hovered.entry.record.task} · {hovered.entry.record.track ?? "—"} ·{" "}
            {getGateVerdict(hovered.entry.record).label}
          </div>
          <div>
            Gain:{" "}
            <strong>{fmtSigned(hovered.entry.record.delta_pts)} pts</strong> ·
            ERR: <strong>{fmtPct(hovered.entry.record.error_reduction_ratio, 1)}</strong>
          </div>
          <div>
            TV: <strong>{fmtNum(hovered.entry.record.tv_vs_base, 4)}</strong> ·
            KL: <strong>{fmtNum(hovered.entry.record.kl_vs_base, 4)}</strong>
          </div>
          <div>
            Δ/TV:{" "}
            <strong>{fmtNum(hovered.entry.record.malleability_per_tv, 1)}</strong>{" "}
            · Grade <strong>{hovered.entry.malleability_grade}</strong>
          </div>
          <div style={{ color: "#38bdf8", fontSize: 10.5, marginTop: 4 }}>
            Click to inspect model profile →
          </div>
        </div>
      )}

      <div className="chart-legend">
        <span className="legend-item">
          <span className="legend-dot" style={{ background: "var(--accent)" }} />
          Pareto frontier
        </span>
        <span className="legend-item">
          <span className="legend-dot" style={{ background: "var(--ok)" }} />
          Promoted
        </span>
        <span className="legend-item">
          <span className="legend-dot" style={{ background: "var(--warn)" }} />
          KL Veto
        </span>
        <span className="legend-item">
          <span className="legend-dot" style={{ background: "var(--bad)" }} />
          TV Veto / Rejected
        </span>
      </div>
    </div>
  );
}
