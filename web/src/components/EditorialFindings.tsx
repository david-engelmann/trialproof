import {
  CRYSTALLIZATION_GAPS,
  fmtNum,
  fmtPct,
  fmtSigned,
  RECORD_BY_ID,
} from "../lib/data";

export function EditorialFindings() {
  const qwen8Std = RECORD_BY_ID.get("qwen3-8b_tpl1_novel_dsl_standard-v1");
  const qwen8Open = RECORD_BY_ID.get("qwen3-8b-klguard_tpl1_novel_dsl_open-v1");
  const gemmaE4bItOpen = RECORD_BY_ID.get("gemma-4-e4b-it-klguard_tpl1_novel_dsl_open-v1");
  const min3Std = RECORD_BY_ID.get("ministral-3-3b-instruct-2512_tpl1_novel_dsl_standard-v1");
  const min3Open = RECORD_BY_ID.get("ministral-3-3b-lr2e5_tpl1_novel_dsl_open-v1");
  const olmoOpen = RECORD_BY_ID.get("olmo-3-1025-7b-lr2e5_tpl1_novel_dsl_open-v1");
  const gemmaE4bBase = RECORD_BY_ID.get("gemma-4-e4b_tpl1_novel_dsl_standard-v1");
  const gemma12bBase = RECORD_BY_ID.get("gemma-4-12b_tpl1_novel_dsl_standard-v1");

  const gapGemma = CRYSTALLIZATION_GAPS.find((g) => g.model_family === "google/gemma-4-e4b");
  const gapApertus = CRYSTALLIZATION_GAPS.find((g) => g.model_family === "swiss-ai/apertus-8b-2509");
  const gapSmol = CRYSTALLIZATION_GAPS.find((g) => g.model_family === "huggingfacetb/smollm3-3b");

  const qwenGain = qwen8Open?.record.delta_pts ?? 77.2;
  const min3Swing = (min3Open?.record.delta_pts ?? 0) - (min3Std?.record.delta_pts ?? 0);

  // Dumbbell scale helper for Finding 03 (-100% to +100% mapped onto SVG)
  const dbX = (frac: number) => 16 + Math.max(0, Math.min(1, frac)) * 188;
  const dumbbellRows = [
    {
      label: "gemma-4-e4b",
      base: gapGemma?.base_err ?? 0,
      inst: gapGemma?.instruct_err ?? 1,
      color: "var(--ok)",
    },
    {
      label: "Apertus-8B",
      base: gapApertus?.base_err ?? 0,
      inst: gapApertus?.instruct_err ?? 0.75,
      color: "var(--accent)",
    },
    {
      label: "SmolLM3-3B",
      base: gapSmol?.base_err ?? 0.38,
      inst: gapSmol?.instruct_err ?? 0,
      color: "var(--bad)",
    },
  ];

  const maxMptv = Math.max(
    1,
    qwen8Std?.record.malleability_per_tv ?? 0,
    qwen8Open?.record.malleability_per_tv ?? 0,
    gemmaE4bItOpen?.record.malleability_per_tv ?? 0
  );

  // Map delta_pts from [-25, +35] for Finding 02 diverging bars
  const minD = -25;
  const maxD = 35;
  const spanD = maxD - minD;
  const zeroPct = ((0 - minD) / spanD) * 100;
  const swingBar = (val: number) => {
    const clamped = Math.max(minD, Math.min(maxD, val));
    const pct = ((clamped - minD) / spanD) * 100;
    return {
      left: `${Math.min(zeroPct, pct)}%`,
      width: `${Math.max(2, Math.abs(pct - zeroPct))}%`,
    };
  };

  return (
    <section className="editorial-grid" aria-label="Four Key Metallurgical Findings">
      {/* Finding 01 */}
      <article className="editorial-card">
        <div className="editorial-copy">
          <span className="finding-tag">01 · open-v1 KL-Guard Rescue</span>
          <div className="editorial-stat cyan">+{qwenGain.toFixed(1)} pp</div>
          <h3 className="editorial-headline">
            KL-guard flips vetoed runs into certified Pareto champions
          </h3>
          <p className="editorial-body">
            <code>Qwen3-8B</code> tripped the KL gate in{" "}
            <code>standard-v1</code> ({fmtNum(qwen8Std?.record.kl_vs_base, 4)}),
            then jumped to{" "}
            <strong>{fmtNum(qwen8Open?.record.malleability_per_tv, 1)} Δ/TV</strong>{" "}
            with certified promotion under <code>open-v1</code>.
          </p>
        </div>

        <div className="editorial-viz">
          <div className="editorial-viz-title">Malleability (Δ / TV)</div>
          <div className="mini-bar-group">
            <div className="mini-bar-item">
              <div className="mini-bar-meta">
                <span>Qwen3-8B (std)</span>
                <span style={{ color: "var(--warn)" }}>
                  {fmtNum(qwen8Std?.record.malleability_per_tv, 0)}*
                </span>
              </div>
              <div className="mini-bar-track">
                <div
                  className="mini-bar-fill"
                  style={{
                    width: `${((qwen8Std?.record.malleability_per_tv ?? 0) / maxMptv) * 100}%`,
                    background: "var(--warn)",
                  }}
                />
              </div>
            </div>
            <div className="mini-bar-item">
              <div className="mini-bar-meta">
                <span>Qwen3-8B (KL-g)</span>
                <span style={{ color: "var(--ok)", fontWeight: 700 }}>
                  {fmtNum(qwen8Open?.record.malleability_per_tv, 0)}
                </span>
              </div>
              <div className="mini-bar-track">
                <div
                  className="mini-bar-fill"
                  style={{
                    width: `${((qwen8Open?.record.malleability_per_tv ?? 0) / maxMptv) * 100}%`,
                    background: "var(--gain-grad)",
                  }}
                />
              </div>
            </div>
            <div className="mini-bar-item">
              <div className="mini-bar-meta">
                <span>gemma-4-E4B-it</span>
                <span style={{ color: "var(--accent)", fontWeight: 700 }}>
                  {fmtNum(gemmaE4bItOpen?.record.malleability_per_tv, 0)}
                </span>
              </div>
              <div className="mini-bar-track">
                <div
                  className="mini-bar-fill"
                  style={{
                    width: `${((gemmaE4bItOpen?.record.malleability_per_tv ?? 0) / maxMptv) * 100}%`,
                    background: "var(--accent)",
                  }}
                />
              </div>
            </div>
          </div>
          <div className="mono" style={{ fontSize: 9.5, color: "var(--ink-3)" }}>
            * Vetoed by KL &gt; 0.4303 in standard-v1
          </div>
        </div>
      </article>

      {/* Finding 02 */}
      <article className="editorial-card">
        <div className="editorial-copy">
          <span className="finding-tag">02 · LR-Forgiveness Split</span>
          <div className="editorial-stat amber">{Math.abs(min3Swing).toFixed(1)} pp</div>
          <h3 className="editorial-headline">
            Lower LR rescues Ministral, but cannot unlock Olmo-3-7B
          </h3>
          <p className="editorial-body">
            Dropping LR to <code>2e-5</code> swung{" "}
            <code>Ministral-3-3B</code> from catastrophic loss to certified
            promotion. <code>Olmo-3-1025-7B</code> collapsed even at tiny KL (
            <code>{fmtNum(olmoOpen?.record.kl_vs_base, 4)}</code>).
          </p>
        </div>

        <div className="editorial-viz">
          <div className="editorial-viz-title">Paired Gain (pts, 0% line)</div>
          <div className="mini-bar-group">
            {[
              { label: "Ministral std", val: min3Std?.record.delta_pts ?? 0, color: "var(--bad)" },
              { label: "Ministral 2e-5", val: min3Open?.record.delta_pts ?? 0, color: "var(--ok)" },
              { label: "Olmo-3 2e-5", val: olmoOpen?.record.delta_pts ?? 0, color: "var(--bad)" },
            ].map((row) => {
              const bar = swingBar(row.val);
              return (
                <div key={row.label} className="mini-bar-item">
                  <div className="mini-bar-meta">
                    <span>{row.label}</span>
                    <span style={{ color: row.color, fontWeight: 700 }}>
                      {fmtSigned(row.val, 1)}
                    </span>
                  </div>
                  <div className="mini-bar-track">
                    <div
                      style={{
                        position: "absolute",
                        top: 0,
                        bottom: 0,
                        left: `${zeroPct}%`,
                        width: 1,
                        background: "var(--chart-axis)",
                      }}
                    />
                    <div
                      style={{
                        position: "absolute",
                        top: 0,
                        bottom: 0,
                        left: bar.left,
                        width: bar.width,
                        borderRadius: 999,
                        background: row.color,
                      }}
                    />
                  </div>
                </div>
              );
            })}
          </div>
          <div className="mono" style={{ fontSize: 9.5, color: "var(--ink-3)" }}>
            Scale: −25 to +35 pts on tpl1_novel_dsl
          </div>
        </div>
      </article>

      {/* Finding 03 */}
      <article className="editorial-card">
        <div className="editorial-copy">
          <span className="finding-tag">03 · Crystallization Regimes</span>
          <div className="editorial-stat violet">3 regimes</div>
          <h3 className="editorial-headline">
            Base vs. Instruct pairs diverge sharply across 7 families
          </h3>
          <p className="editorial-body">
            Post-training can scaffold plasticity (<code>gemma-4-e4b</code>,{" "}
            <code>Apertus-8B</code>), crystallize it (<code>SmolLM3-3B</code>),
            or leave both halves saturated/stalled.
          </p>
        </div>

        <div className="editorial-viz">
          <div className="editorial-viz-title">Base (○) → Instruct (●) ERR</div>
          <svg
            viewBox="0 0 220 98"
            className="mini-dumbbell-svg"
            role="img"
            aria-label="Dumbbell plot comparing Base and Instruct ERR"
          >
            {[0, 0.5, 1].map((t) => (
              <line
                key={t}
                x1={dbX(t)}
                x2={dbX(t)}
                y1="6"
                y2="82"
                stroke="var(--chart-grid)"
                strokeWidth="1"
              />
            ))}
            {dumbbellRows.map((d, i) => {
              const y = 20 + i * 26;
              return (
                <g key={d.label}>
                  <text
                    x={dbX(0)}
                    y={y - 7}
                    fill="var(--ink-2)"
                    fontSize="8.5"
                    fontFamily="SF Mono, ui-monospace, Menlo, monospace"
                  >
                    {d.label}
                  </text>
                  <line
                    x1={dbX(d.base)}
                    x2={dbX(d.inst)}
                    y1={y}
                    y2={y}
                    stroke={d.color}
                    strokeWidth="2.5"
                    strokeLinecap="round"
                  />
                  <circle
                    cx={dbX(d.base)}
                    cy={y}
                    r="4"
                    fill="var(--surface-sunk)"
                    stroke="var(--ink-2)"
                    strokeWidth="1.6"
                  />
                  <circle cx={dbX(d.inst)} cy={y} r="4.5" fill={d.color} />
                </g>
              );
            })}
            <text x={dbX(0)} y="94" fill="var(--ink-3)" fontSize="8" fontFamily="monospace">
              0%
            </text>
            <text
              x={dbX(0.5)}
              y="94"
              textAnchor="middle"
              fill="var(--ink-3)"
              fontSize="8"
              fontFamily="monospace"
            >
              50%
            </text>
            <text
              x={dbX(1)}
              y="94"
              textAnchor="end"
              fill="var(--ink-3)"
              fontSize="8"
              fontFamily="monospace"
            >
              100%
            </text>
          </svg>
        </div>
      </article>

      {/* Finding 04 */}
      <article className="editorial-card">
        <div className="editorial-copy">
          <span className="finding-tag">04 · Gemma 4 Base Scaling</span>
          <div className="editorial-stat sky">3× cliff</div>
          <h3 className="editorial-headline">
            Uninstructed Gemma 4 jumps from floor to 100% between 4B and 12B
          </h3>
          <p className="editorial-body">
            Scaling the base checkpoint 3× erases the bottleneck on{" "}
            <code>tpl1_novel_dsl</code>: <code>E4B</code> barely moves, while{" "}
            <code>12B</code> solves every held-out item (KL-vetoed in{" "}
            <code>standard-v1</code>).
          </p>
        </div>

        <div className="editorial-viz">
          <div className="editorial-viz-title">Uninstructed Base ERR</div>
          <div className="mini-bar-group">
            <div className="mini-bar-item">
              <div className="mini-bar-meta">
                <span>gemma-4-E4B (base)</span>
                <span style={{ color: "var(--ink-2)" }}>
                  {fmtPct(gemmaE4bBase?.record.error_reduction_ratio, 1)}
                </span>
              </div>
              <div className="mini-bar-track">
                <div
                  className="mini-bar-fill"
                  style={{
                    width: `${Math.max(4, (gemmaE4bBase?.record.error_reduction_ratio ?? 0) * 100)}%`,
                    background: "var(--ink-3)",
                  }}
                />
              </div>
            </div>
            <div className="mini-bar-item">
              <div className="mini-bar-meta">
                <span>gemma-4-12B (base)</span>
                <span style={{ color: "var(--accent)", fontWeight: 700 }}>
                  {fmtPct(gemma12bBase?.record.error_reduction_ratio, 1)}
                </span>
              </div>
              <div className="mini-bar-track">
                <div
                  className="mini-bar-fill"
                  style={{
                    width: `${(gemma12bBase?.record.error_reduction_ratio ?? 1) * 100}%`,
                    background: "var(--gain-grad)",
                  }}
                />
              </div>
            </div>
          </div>
          <div className="mono" style={{ fontSize: 9.5, color: "var(--ink-3)" }}>
            Zero-contamination tpl1_novel_dsl (n=500 paired)
          </div>
        </div>
      </article>
    </section>
  );
}
