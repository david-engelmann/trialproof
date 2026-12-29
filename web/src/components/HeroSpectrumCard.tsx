import { useMemo, useState } from "react";
import {
  fmtNum,
  fmtPct,
  fmtSigned,
  modelToSlug,
  RECORDS,
  shortModelName,
} from "../lib/data";
import { getGateVerdict } from "../lib/picker";
import type { EnrichedRecord } from "../lib/types";
import { VerdictBadge } from "./VerdictBadge";

interface HeroSpectrumCardProps {
  navigate: (to: string) => void;
}

const SVG_W = 460;
const SVG_H = 118;
const ZERO_Y = 82;
const MAX_POS_H = 66;
const MAX_NEG_H = 26;

function barColor(er: EnrichedRecord): string {
  const v = getGateVerdict(er.record).kind;
  if (er.on_pareto_frontier && v === "promoted") return "url(#spectrumGainGrad)";
  if (v === "promoted") return "var(--ok)";
  if (v === "kl_veto" || v === "gate_veto") return "var(--warn)";
  if (v === "tv_veto" || v === "rejected") return "var(--bad)";
  return "var(--ink-3)";
}

export function HeroSpectrumCard({ navigate }: HeroSpectrumCardProps) {
  const scored = useMemo(() => {
    return RECORDS.filter((er) => er.record.malleability_per_tv != null)
      .slice()
      .sort(
        (a, b) =>
          (b.record.malleability_per_tv ?? -1e9) -
          (a.record.malleability_per_tv ?? -1e9)
      );
  }, []);

  const top3Champions = useMemo(() => {
    return scored
      .filter((er) => er.record.paired_stats?.promote === true)
      .slice(0, 3);
  }, [scored]);

  const maxAbsPos = useMemo(
    () =>
      Math.max(
        1,
        ...scored.map((er) => Math.max(0, er.record.malleability_per_tv ?? 0))
      ),
    [scored]
  );

  const maxAbsNeg = useMemo(
    () =>
      Math.max(
        1,
        ...scored.map((er) => Math.max(0, -(er.record.malleability_per_tv ?? 0)))
      ),
    [scored]
  );

  const [selectedIdx, setSelectedIdx] = useState(0);
  const safeIdx = Math.min(Math.max(0, selectedIdx), Math.max(0, scored.length - 1));
  const active = scored[safeIdx];

  if (!active) return null;

  const r = active.record;
  const slug = modelToSlug(r.model);
  const isCertifiedPareto =
    active.on_pareto_frontier && r.paired_stats?.promote === true;
  const barStep = SVG_W / Math.max(1, scored.length);
  const barW = Math.max(4, barStep - 3);

  const step = (delta: number) => {
    setSelectedIdx((i) => (i + delta + scored.length) % scored.length);
  };

  return (
    <div className="spectrum-card" aria-label="Interactive Malleability Spectrum">
      <div className="spectrum-head">
        <div>
          <div className="spectrum-kicker">Malleability Spectrum · {scored.length} Scored Runs</div>
          <h2 className="spectrum-title">Gain per unit TV drift (Δ / TV)</h2>
        </div>
        <div className="stepper">
          <button
            type="button"
            className="step-btn"
            onClick={() => step(-1)}
            aria-label="Previous run"
          >
            ‹
          </button>
          <span className="step-counter">
            {safeIdx + 1}/{scored.length}
          </span>
          <button
            type="button"
            className="step-btn"
            onClick={() => step(1)}
            aria-label="Next run"
          >
            ›
          </button>
        </div>
      </div>

      <div className="spectrum-bars-wrap">
        <svg
          viewBox={`0 0 ${SVG_W} ${SVG_H}`}
          className="spectrum-svg"
          role="img"
          aria-label="Sorted vertical bar spectrum of malleability per TV across all scored runs"
        >
          <defs>
            <linearGradient id="spectrumGainGrad" x1="0" y1="1" x2="0" y2="0">
              <stop offset="0%" stopColor="var(--gain-start)" />
              <stop offset="100%" stopColor="var(--gain-end)" />
            </linearGradient>
          </defs>

          {/* Subtle zero baseline */}
          <line
            x1="0"
            x2={SVG_W}
            y1={ZERO_Y}
            y2={ZERO_Y}
            stroke="var(--chart-axis)"
            strokeWidth="1"
          />

          {/* Bars */}
          {scored.map((er, i) => {
            const val = er.record.malleability_per_tv ?? 0;
            const isActive = i === safeIdx;
            const x = i * barStep + (barStep - barW) / 2;

            // Gentle sqrt scale so both mid-tier champions and #1 read clearly
            let y: number;
            let h: number;
            if (val >= 0) {
              const frac = Math.sqrt(val / maxAbsPos);
              h = Math.max(3, frac * MAX_POS_H);
              y = ZERO_Y - h;
            } else {
              const frac = Math.sqrt(Math.abs(val) / maxAbsNeg);
              h = Math.max(3, frac * MAX_NEG_H);
              y = ZERO_Y;
            }

            return (
              <g
                key={er.id}
                className="spectrum-bar-hit"
                onClick={() => setSelectedIdx(i)}
                onMouseEnter={() => setSelectedIdx(i)}
              >
                <rect
                  x={i * barStep}
                  y={0}
                  width={barStep}
                  height={SVG_H}
                  fill="transparent"
                />
                {isActive && (
                  <rect
                    x={x - 1.5}
                    y={6}
                    width={barW + 3}
                    height={SVG_H - 12}
                    rx="3"
                    fill="var(--accent-soft)"
                    stroke="var(--accent-border)"
                    strokeWidth="1"
                  />
                )}
                <rect
                  className="bar-rect"
                  x={x}
                  y={y}
                  width={barW}
                  height={h}
                  rx="2"
                  fill={barColor(er)}
                  opacity={isActive ? 1 : 0.62}
                />
              </g>
            );
          })}
        </svg>
        <div className="spectrum-axis-row">
          <span>Highest Δ/TV ({fmtNum(scored[0]?.record.malleability_per_tv, 0)})</span>
          <span>0 baseline</span>
          <span>
            Lowest ({fmtNum(scored[scored.length - 1]?.record.malleability_per_tv, 0)})
          </span>
        </div>
      </div>

      <div className="spectrum-detail">
        <div className="spectrum-detail-top">
          <div style={{ minWidth: 0 }}>
            <div className="spectrum-model-name">
              {shortModelName(r.model)}
              {isCertifiedPareto && (
                <span
                  className="badge badge-pareto"
                  style={{ marginLeft: 7, verticalAlign: "middle" }}
                >
                  ★ Pareto
                </span>
              )}
            </div>
            <div className="spectrum-model-meta">
              {r.task} · {r.track ?? "—"} · {r.region ?? "—"}
            </div>
          </div>
          <VerdictBadge record={r} />
        </div>

        <div className="spectrum-metrics">
          <div className="spectrum-metric">
            <div className="spectrum-metric-k">Base → Post-RL</div>
            <div className="spectrum-metric-v">
              {fmtPct(r.base_accuracy, 1)} → {fmtPct(r.cand_accuracy, 1)}
            </div>
          </div>
          <div className="spectrum-metric">
            <div className="spectrum-metric-k">TV Drift</div>
            <div className="spectrum-metric-v">
              {fmtNum(r.tv_vs_base, 4)}
            </div>
          </div>
          <div className="spectrum-metric">
            <div className="spectrum-metric-k">Δ / TV Score</div>
            <div
              className="spectrum-metric-v"
              style={{ color: (r.malleability_per_tv ?? 0) >= 0 ? "var(--ok)" : "var(--bad)" }}
            >
              {fmtNum(r.malleability_per_tv, 1)}
            </div>
          </div>
        </div>

        <div className="spectrum-detail-foot">
          <span className="mono tnum">
            95% Wilson CI: [{fmtPct(active.cand_ci95[0], 1)}, {fmtPct(active.cand_ci95[1], 1)}]
          </span>
          <a
            href={`/models/${slug}`}
            className="mono"
            style={{ fontWeight: 700, whiteSpace: "nowrap" }}
            onClick={(e) => {
              e.preventDefault();
              navigate(`/models/${slug}`);
            }}
          >
            Open profile ↗
          </a>
        </div>
      </div>

      <div className="spectrum-champions">
        <div className="spectrum-champ-head">
          <span className="spectrum-kicker">Top 3 Certified Champions</span>
          <span className="mono" style={{ fontSize: 10, color: "var(--ink-3)" }}>
            promote: true
          </span>
        </div>
        {top3Champions.map((er, rank) => {
          const idx = scored.findIndex((s) => s.id === er.id);
          const isPareto =
            er.on_pareto_frontier && er.record.paired_stats?.promote === true;
          return (
            <button
              key={er.id}
              type="button"
              className={`spectrum-champ-row${idx === safeIdx ? " selected" : ""}`}
              onClick={() => {
                if (idx >= 0) setSelectedIdx(idx);
              }}
            >
              <span className="champ-rank">#{rank + 1}</span>
              <span className="champ-name">
                {shortModelName(er.record.model)}{" "}
                <span style={{ color: "var(--ink-3)", fontWeight: 500, fontSize: 11 }}>
                  · {fmtSigned(er.record.delta_pts, 1)} pts
                </span>
                {isPareto && (
                  <span style={{ color: "var(--accent)", marginLeft: 5 }} title="Certified Pareto Champion">
                    ★
                  </span>
                )}
              </span>
              <span className="champ-score">
                {fmtNum(er.record.malleability_per_tv, 1)}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}
