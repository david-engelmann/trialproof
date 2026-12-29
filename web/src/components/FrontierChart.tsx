import { useMemo, useState } from "react";
import { fmtNum, fmtPct, fmtSigned, modelToSlug, shortModelName } from "../lib/data";
import { getGateVerdict, TV_GATE_MAX } from "../lib/picker";
import type { EnrichedRecord } from "../lib/types";

interface FrontierChartProps {
  records: EnrichedRecord[];
  onSelectModel: (slug: string) => void;
  activeId?: string | null;
  onActiveIdChange?: (id: string | null) => void;
}

const W = 640;
const H = 392;
// Dedicated top band (top = 46) holds the TV cap badge completely outside the dot cluster
const PAD = { top: 46, right: 26, bottom: 50, left: 56 };
const PLOT_W = W - PAD.left - PAD.right;
const PLOT_H = H - PAD.top - PAD.bottom;

export function FrontierChart({
  records,
  onSelectModel,
  activeId = null,
  onActiveIdChange,
}: FrontierChartProps) {
  const [internalHovered, setInternalHovered] = useState<string | null>(null);
  const currentId = activeId ?? internalHovered;

  const setHovered = (id: string | null) => {
    setInternalHovered(id);
    onActiveIdChange?.(id);
  };

  const pts = useMemo(
    () => records.filter((er) => er.record.tv_vs_base != null),
    [records]
  );

  const { maxTv, minDt, maxDt } = useMemo(() => {
    const tvs = pts.map((p) => p.record.tv_vs_base ?? 0);
    const dts = pts.map((p) => p.record.delta_pts);
    return {
      maxTv: Math.max(0.145, ...tvs.map((v) => v * 1.08)),
      minDt: Math.min(-24, ...dts.map((v) => v - 5)),
      maxDt: Math.max(106, ...dts.map((v) => v + 6)),
    };
  }, [pts]);

  const xScale = (tv: number) => PAD.left + (tv / maxTv) * PLOT_W;
  const yScale = (dt: number) =>
    PAD.top + PLOT_H - ((dt - minDt) / (maxDt - minDt)) * PLOT_H;

  const certifiedParetoPts = useMemo(
    () => pts.filter((p) => p.on_pareto_frontier && p.record.paired_stats?.promote === true),
    [pts]
  );

  const tvTicks = [0, 0.03, 0.068, 0.1, 0.14].filter((v) => v <= maxTv + 0.002);
  const dtTicks = [-20, 0, 25, 50, 75, 100].filter(
    (v) => v >= minDt - 1 && v <= maxDt + 1
  );

  const isCertifiedPareto = (er: EnrichedRecord) =>
    er.on_pareto_frontier && er.record.paired_stats?.promote === true;

  const isVetoedPareto = (er: EnrichedRecord) =>
    er.on_pareto_frontier && er.record.paired_stats?.promote !== true;

  const colorFor = (er: EnrichedRecord) => {
    if (isCertifiedPareto(er)) return "var(--accent)";
    const v = getGateVerdict(er.record).kind;
    if (v === "promoted") return "var(--ok)";
    if (v === "kl_veto" || v === "gate_veto") return "var(--warn)";
    if (v === "tv_veto" || v === "rejected") return "var(--bad)";
    return "var(--ink-3)";
  };

  const activeEntry = useMemo(() => {
    if (!currentId) return null;
    const er = pts.find((p) => p.id === currentId);
    if (!er) return null;
    const cx = xScale(er.record.tv_vs_base ?? 0);
    const cy = yScale(er.record.delta_pts);
    return { er, px: (cx / W) * 100, py: (cy / H) * 100 };
  }, [currentId, pts, maxTv, minDt, maxDt]);

  const capX = xScale(TV_GATE_MAX);

  return (
    <div className="chart-wrap">
      <svg
        viewBox={`0 0 ${W} ${H}`}
        className="chart-svg"
        role="img"
        aria-label="Malleability Frontier scatter plot of Paired Gain vs TV Drift (256 TPL-1 / 512 SQL anchors)"
      >
        <defs>
          <linearGradient id="frontierSafeGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="var(--ok)" stopOpacity="0.11" />
            <stop offset="100%" stopColor="var(--ok)" stopOpacity="0.01" />
          </linearGradient>
        </defs>

        {/* Safe TV + positive gain quadrant */}
        <rect
          x={xScale(0)}
          y={PAD.top}
          width={Math.max(0, xScale(Math.min(TV_GATE_MAX, maxTv)) - xScale(0))}
          height={Math.max(0, yScale(0) - PAD.top)}
          fill="url(#frontierSafeGrad)"
        />

        {/* Grid lines */}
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

        {/* Dedicated top band pill for TV <= 0.068 cap (never overlaps dots!) */}
        <line
          x1={capX}
          x2={capX}
          y1={28}
          y2={PAD.top}
          stroke="var(--bad)"
          strokeWidth="1.2"
          opacity="0.75"
        />
        <rect
          x={capX - 44}
          y={10}
          width="88"
          height="20"
          rx="10"
          fill="var(--bad-soft)"
          stroke="var(--bad-border)"
          strokeWidth="1"
        />
        <text
          x={capX}
          y={23.5}
          textAnchor="middle"
          fill="var(--bad)"
          fontSize="10"
          fontFamily="SF Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
          fontWeight="700"
        >
          TV ≤ 0.068
        </text>

        {/* Subtle label for certified promotion zone */}
        <text
          x={PAD.left + 10}
          y={PAD.top + 16}
          fill="var(--ok)"
          fontSize="9.5"
          fontFamily="SF Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
          fontWeight="650"
          opacity="0.78"
        >
          SAFE GAIN ZONE
        </text>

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
            y={PAD.top + PLOT_H + 17}
            textAnchor="middle"
            fill={t === TV_GATE_MAX ? "var(--bad)" : "var(--ink-3)"}
            fontSize="10"
            fontFamily="SF Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {t === TV_GATE_MAX ? "0.068" : t.toFixed(2)}
          </text>
        ))}
        {dtTicks.map((d) => (
          <text
            key={`ty-${d}`}
            x={PAD.left - 9}
            y={yScale(d) + 3.5}
            textAnchor="end"
            fill="var(--ink-3)"
            fontSize="10"
            fontFamily="SF Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {d > 0 ? `+${d}` : d}
          </text>
        ))}

        {/* Axis titles */}
        <text
          x={PAD.left + PLOT_W / 2}
          y={H - 12}
          textAnchor="middle"
          fill="var(--ink-2)"
          fontSize="11"
          fontWeight="600"
        >
          TV Drift vs. Base (256 TPL-1 / 512 SQL anchors; lower is cleaner)
        </text>
        <text
          x={16}
          y={PAD.top + PLOT_H / 2}
          textAnchor="middle"
          fill="var(--ink-2)"
          fontSize="11"
          fontWeight="600"
          transform={`rotate(-90 16 ${PAD.top + PLOT_H / 2})`}
        >
          Paired Gain (delta_pts)
        </text>

        {/* Data points */}
        {pts.map((er) => {
          const tv = er.record.tv_vs_base ?? 0;
          const dt = er.record.delta_pts;
          const cx = xScale(tv);
          const cy = yScale(dt);
          const isHovered = currentId === er.id;
          const certPareto = isCertifiedPareto(er);
          const vetoPareto = isVetoedPareto(er);
          const r = certPareto ? 8 : isHovered ? 8 : 5.6;
          const col = colorFor(er);
          return (
            <g
              key={er.id}
              className="chart-point"
              onMouseEnter={() => setHovered(er.id)}
              onMouseLeave={() => setHovered(null)}
              onClick={() => onSelectModel(modelToSlug(er.record.model))}
            >
              {certPareto && (
                <circle
                  cx={cx}
                  cy={cy}
                  r={isHovered ? 16 : 13.5}
                  fill="var(--accent)"
                  fillOpacity="0.14"
                  stroke="var(--accent)"
                  strokeWidth="1.4"
                />
              )}
              {vetoPareto && (
                <circle
                  cx={cx}
                  cy={cy}
                  r={isHovered ? 13 : 11}
                  fill="none"
                  stroke="var(--bad)"
                  strokeWidth="1.3"
                  strokeDasharray="3 2.5"
                />
              )}
              {isHovered && !certPareto && !vetoPareto && (
                <circle
                  cx={cx}
                  cy={cy}
                  r={12}
                  fill={col}
                  fillOpacity="0.18"
                  stroke={col}
                  strokeWidth="1.2"
                />
              )}
              <circle
                cx={cx}
                cy={cy}
                r={r}
                fill={col}
                fillOpacity={currentId && !isHovered ? 0.42 : 0.95}
                stroke="var(--surface)"
                strokeWidth={isHovered ? 2.2 : 1.4}
              />
            </g>
          );
        })}

        {/* Quiet direct label for certified Pareto champion */}
        {certifiedParetoPts.map((p) => {
          const cx = xScale(p.record.tv_vs_base ?? 0);
          const cy = yScale(p.record.delta_pts);
          return (
            <text
              key={`lbl-${p.id}`}
              x={cx + 16}
              y={cy + 3.5}
              fill="var(--accent)"
              fontSize="10"
              fontFamily="SF Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
              fontWeight="700"
              style={{ pointerEvents: "none" }}
            >
              ★ {shortModelName(p.record.model)}
            </text>
          );
        })}
      </svg>

      {activeEntry && (
        <div
          className="chart-tooltip tnum"
          style={{
            left: activeEntry.px > 56 ? undefined : `${Math.min(activeEntry.px + 3, 56)}%`,
            right: activeEntry.px > 56 ? `${Math.min(100 - activeEntry.px + 3, 54)}%` : undefined,
            top: `${Math.max(activeEntry.py - 14, 2)}%`,
          }}
        >
          <div style={{ fontWeight: 720, marginBottom: 2 }}>
            {shortModelName(activeEntry.er.record.model)}
          </div>
          <div style={{ color: "#94a3b8", fontSize: 10.5, marginBottom: 6 }}>
            {activeEntry.er.record.task} · {activeEntry.er.record.track ?? "—"} ·{" "}
            {getGateVerdict(activeEntry.er.record).label}
          </div>
          <div>
            Gain:{" "}
            <strong>{fmtSigned(activeEntry.er.record.delta_pts)} pts</strong> ·
            ERR:{" "}
            <strong>{fmtPct(activeEntry.er.record.error_reduction_ratio, 1)}</strong>
          </div>
          <div>
            TV: <strong>{fmtNum(activeEntry.er.record.tv_vs_base, 4)}</strong> ·
            KL: <strong>{fmtNum(activeEntry.er.record.kl_vs_base, 4)}</strong>
          </div>
          <div>
            Δ/TV:{" "}
            <strong>
              {fmtNum(activeEntry.er.record.malleability_per_tv, 1)}
            </strong>{" "}
            · Grade <strong>{activeEntry.er.malleability_grade}</strong>
          </div>
          <div style={{ color: "#38bdf8", fontSize: 10.5, marginTop: 5 }}>
            Click to inspect profile →
          </div>
        </div>
      )}

      <div className="chart-legend">
        <span className="legend-pill">
          <span className="legend-dot" style={{ background: "var(--accent)" }} />
          Certified Pareto ({certifiedParetoPts.length})
        </span>
        <span className="legend-pill">
          <span className="legend-dot" style={{ background: "var(--ok)" }} />
          Promoted
        </span>
        <span className="legend-pill">
          <span className="legend-dot" style={{ background: "var(--warn)" }} />
          KL Veto
        </span>
        <span className="legend-pill">
          <span className="legend-dot" style={{ background: "var(--bad)" }} />
          TV Veto / Rejected
        </span>
        <span className="legend-pill">
          <span className="legend-ring" />
          TV-vetoed frontier (excl. from champions)
        </span>
      </div>
    </div>
  );
}
