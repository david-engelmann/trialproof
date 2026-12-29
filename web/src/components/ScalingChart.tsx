import { useMemo, useState } from "react";
import { fmtNum, fmtPct, modelToSlug, shortModelName, SPEC_BY_MODEL } from "../lib/data";
import { getGateVerdict } from "../lib/picker";
import type { EnrichedRecord } from "../lib/types";

interface ScalingChartProps {
  records: EnrichedRecord[];
  onSelectModel: (slug: string) => void;
}

const W = 900;
const H = 320;
const PAD = { top: 28, right: 32, bottom: 48, left: 58 };
const PLOT_W = W - PAD.left - PAD.right;
const PLOT_H = H - PAD.top - PAD.bottom;

export function ScalingChart({ records, onSelectModel }: ScalingChartProps) {
  const [hoveredId, setHoveredId] = useState<string | null>(null);

  const minLog = Math.log10(0.45);
  const maxLog = Math.log10(34);
  const minErr = -0.32;
  const maxErr = 1.1;

  const xScale = (paramsB: number) =>
    PAD.left + ((Math.log10(paramsB) - minLog) / (maxLog - minLog)) * PLOT_W;
  const yScale = (err: number) =>
    PAD.top + PLOT_H - ((err - minErr) / (maxErr - minErr)) * PLOT_H;

  // Deterministic collision-free stacking/fanning for clustered points (e.g. 0% ERR and 100% ERR)
  const plottedPts = useMemo(() => {
    const raw = records
      .filter(
        (er) =>
          er.record.task === "tpl1_novel_dsl" ||
          er.record.task === "tpl1_novel_dsl_v2"
      )
      .map((er) => {
        const spec = SPEC_BY_MODEL.get(er.record.model.toLowerCase());
        const paramsB = er.record.params_b ?? spec?.params_b ?? null;
        return paramsB != null && paramsB > 0
          ? { er, paramsB, ax: xScale(paramsB), ay: yScale(er.record.error_reduction_ratio) }
          : null;
      })
      .filter(
        (x): x is { er: EnrichedRecord; paramsB: number; ax: number; ay: number } =>
          x !== null
      )
      .sort((a, b) => a.ax - b.ax || a.ay - b.ay || a.er.id.localeCompare(b.er.id));

    const placed: {
      er: EnrichedRecord;
      paramsB: number;
      ax: number;
      ay: number;
      cx: number;
      cy: number;
      shifted: boolean;
    }[] = [];

    const MIN_DIST = 14.5;
    for (const p of raw) {
      let cx = p.ax;
      let cy = p.ay;

      // Try clean deterministic fan candidates around the true anchor
      const candidates: [number, number][] = [[0, 0]];
      for (let ring = 1; ring <= 4; ring++) {
        const dy = ring * 15;
        candidates.push([0, -dy], [0, dy], [-ring * 13, 0], [ring * 13, 0]);
        candidates.push([-12 * ring, -10 * ring], [12 * ring, -10 * ring]);
        candidates.push([-12 * ring, 10 * ring], [12 * ring, 10 * ring]);
      }

      for (const [dx, dy] of candidates) {
        const tx = Math.max(PAD.left + 8, Math.min(PAD.left + PLOT_W - 8, p.ax + dx));
        const ty = Math.max(PAD.top + 8, Math.min(PAD.top + PLOT_H - 8, p.ay + dy));
        const collides = placed.some(
          (q) => Math.hypot(q.cx - tx, q.cy - ty) < MIN_DIST
        );
        if (!collides) {
          cx = tx;
          cy = ty;
          break;
        }
      }

      placed.push({
        ...p,
        cx,
        cy,
        shifted: Math.hypot(cx - p.ax, cy - p.ay) > 2.5,
      });
    }
    return placed;
  }, [records]);

  const paramTicks = [0.6, 1.7, 3, 4, 8, 12, 20, 26];
  const errTicks = [-0.25, 0, 0.25, 0.5, 0.75, 1.0];

  const colorFor = (er: EnrichedRecord) => {
    if (er.on_pareto_frontier && er.record.paired_stats?.promote === true) {
      return "var(--accent)";
    }
    const v = getGateVerdict(er.record).kind;
    if (v === "promoted") return "var(--ok)";
    if (v === "kl_veto" || v === "gate_veto") return "var(--warn)";
    if (v === "tv_veto" || v === "rejected") return "var(--bad)";
    return "var(--ink-3)";
  };

  const active = useMemo(() => {
    if (!hoveredId) return null;
    const p = plottedPts.find((x) => x.er.id === hoveredId);
    if (!p) return null;
    return { ...p, px: (p.cx / W) * 100, py: (p.cy / H) * 100 };
  }, [hoveredId, plottedPts]);

  return (
    <div className="chart-wrap">
      <svg
        viewBox={`0 0 ${W} ${H}`}
        className="chart-svg"
        role="img"
        aria-label="Scaling curve plotting log parameter count vs Error Reduction Ratio on tpl1_novel_dsl and tpl1_novel_dsl_v2 with collision-free offsets"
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
            y={PAD.top + PLOT_H + 17}
            textAnchor="middle"
            fill="var(--ink-3)"
            fontSize="10"
            fontFamily="SF Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {p}B
          </text>
        ))}
        {errTicks.map((e) => (
          <text
            key={`ty-${e}`}
            x={PAD.left - 9}
            y={yScale(e) + 3.5}
            textAnchor="end"
            fill="var(--ink-3)"
            fontSize="10"
            fontFamily="SF Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
          >
            {`${Math.round(e * 100)}%`}
          </text>
        ))}

        <text
          x={PAD.left + PLOT_W / 2}
          y={H - 12}
          textAnchor="middle"
          fill="var(--ink-2)"
          fontSize="11"
          fontWeight="600"
        >
          Checkpoint Parameters (log scale, tpl1_novel_dsl / v2 · n = 500 paired)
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
          Error Reduction Ratio (ERR)
        </text>

        {/* Faint leader lines back to true coordinates for shifted dots */}
        {plottedPts.map(({ er, ax, ay, cx, cy, shifted }) =>
          shifted ? (
            <line
              key={`ld-${er.id}`}
              x1={ax}
              y1={ay}
              x2={cx}
              y2={cy}
              stroke="var(--chart-axis)"
              strokeWidth="0.9"
              strokeDasharray="2 2"
              opacity={hoveredId === er.id ? 0.9 : 0.45}
            />
          ) : null
        )}

        {/* Dots */}
        {plottedPts.map(({ er, cx, cy }) => {
          const isHovered = hoveredId === er.id;
          const certPareto =
            er.on_pareto_frontier && er.record.paired_stats?.promote === true;
          const col = colorFor(er);
          return (
            <g
              key={er.id}
              className="chart-point"
              onMouseEnter={() => setHoveredId(er.id)}
              onMouseLeave={() => setHoveredId(null)}
              onClick={() => onSelectModel(modelToSlug(er.record.model))}
            >
              {(certPareto || isHovered) && (
                <circle
                  cx={cx}
                  cy={cy}
                  r={certPareto ? 12.5 : 11}
                  fill={col}
                  fillOpacity="0.16"
                  stroke={col}
                  strokeWidth="1.2"
                />
              )}
              <circle
                cx={cx}
                cy={cy}
                r={certPareto ? 7.5 : isHovered ? 7.5 : 5.8}
                fill={col}
                fillOpacity={hoveredId && !isHovered ? 0.4 : 0.95}
                stroke="var(--surface)"
                strokeWidth={isHovered ? 2.1 : 1.4}
              />
            </g>
          );
        })}
      </svg>

      {active && (
        <div
          className="chart-tooltip tnum"
          style={{
            left: active.px > 62 ? undefined : `${Math.min(active.px + 2.5, 62)}%`,
            right: active.px > 62 ? `${Math.min(100 - active.px + 2.5, 55)}%` : undefined,
            top: `${Math.max(active.py - 16, 2)}%`,
          }}
        >
          <div style={{ fontWeight: 720, marginBottom: 2 }}>
            {shortModelName(active.er.record.model)}
          </div>
          <div style={{ color: "#94a3b8", fontSize: 10.5, marginBottom: 6 }}>
            {active.er.record.params_b ?? active.paramsB}B ·{" "}
            {active.er.record.task === "tpl1_novel_dsl_v2" ? "tpl1-v2 · " : ""}
            {active.er.record.region ?? "—"} ·{" "}
            {active.er.record.track ?? "—"} ·{" "}
            {getGateVerdict(active.er.record).label}
          </div>
          <div>
            ERR:{" "}
            <strong>
              {fmtPct(active.er.record.error_reduction_ratio, 1)}
            </strong>{" "}
            ({fmtPct(active.er.record.base_accuracy, 1)} →{" "}
            {fmtPct(active.er.record.cand_accuracy, 1)})
          </div>
          <div>
            Δ/TV:{" "}
            <strong>{fmtNum(active.er.record.malleability_per_tv, 1)}</strong> ·
            TV: <strong>{fmtNum(active.er.record.tv_vs_base, 4)}</strong>
          </div>
          <div style={{ color: "#38bdf8", fontSize: 10.5, marginTop: 5 }}>
            Click to inspect profile →
          </div>
        </div>
      )}

      <div className="chart-legend">
        <span className="legend-pill">
          <span className="legend-dot" style={{ background: "var(--accent)" }} />
          Certified Pareto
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
        <span className="legend-item" style={{ marginLeft: "auto" }}>
          Dashed stems mark deterministic offsets for overlapping 0% / 100% ERR clusters.
        </span>
      </div>
    </div>
  );
}
