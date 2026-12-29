import { useMemo, useState } from "react";
import { FrontierChart } from "../components/FrontierChart";
import { ScalingChart } from "../components/ScalingChart";
import { GradeBadge, VerdictBadge } from "../components/VerdictBadge";
import {
  CRYSTALLIZATION_GAPS,
  fmtNum,
  fmtPct,
  fmtSigned,
  INDEX,
  LAUNCH_MATRIX,
  modelToSlug,
  PROMOTED_COUNT,
  RECORD_BY_ID,
  RECORDS,
  resolveQuantFormat,
  shortModelName,
} from "../lib/data";

interface OverviewPageProps {
  navigate: (to: string) => void;
}

export function OverviewPage({ navigate }: OverviewPageProps) {
  const [trackFilter, setTrackFilter] = useState<string>("ALL");
  const [regionFilter, setRegionFilter] = useState<string>("ALL");
  const [quantFilter, setQuantFilter] = useState<string>("ALL");
  const [promotedOnly, setPromotedOnly] = useState<boolean>(false);

  const filteredRecords = useMemo(() => {
    return RECORDS.filter((er) => {
      const r = er.record;
      if (trackFilter !== "ALL" && r.track !== trackFilter) return false;
      if (regionFilter !== "ALL" && (r.region ?? "") !== regionFilter) return false;
      if (quantFilter !== "ALL") {
        const q = resolveQuantFormat(r.model, r.quant_format).toLowerCase();
        if (q !== quantFilter.toLowerCase()) return false;
      }
      if (promotedOnly && r.paired_stats?.promote !== true) return false;
      return true;
    });
  }, [trackFilter, regionFilter, quantFilter, promotedOnly]);

  const paretoRecords = useMemo(
    () =>
      RECORDS.filter(
        (er) => er.on_pareto_frontier && er.record.paired_stats?.promote === true
      ).sort(
        (a, b) => (b.record.malleability_per_tv ?? 0) - (a.record.malleability_per_tv ?? 0)
      ),
    []
  );

  // Pull exact numbers for the 4 Study Findings directly from canonical generated.json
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

  return (
    <div>
      <section className="hero">
        <span className="eyebrow">
          Suite v1 · Materials Testing Laboratory · Apache-2.0 / MIT
        </span>
        <h1 className="page-title">
          Measure how open-weight models bend under RL — not just where they start.
        </h1>
        <p className="page-lead">
          Static leaderboards report zero-shot accuracy alone.{" "}
          <strong>trialproof</strong> stress-tests checkpoints as trainable
          materials: pairing every <strong>Pre-RL Base</strong> evaluation
          against its <strong>Post-RL Refined</strong> twin on frozen splits
          with Total Variation drift (256 anchors for TPL-1 runs, 35/40; 512
          anchors for SQL runs, 5/40), KL/TV promotion gates, Crystallization
          Gaps, and a deterministic <code>TPL-1</code> DSL verifier (
          <code>suite-v1</code> checks whether an answer passes all 5 random
          test cases; <code>tpl1-v2</code> adds branch-and-boundary coverage).
        </p>
        <div className="hero-actions">
          <a
            href="/leaderboard"
            className="btn btn-primary"
            onClick={(e) => {
              e.preventDefault();
              navigate("/leaderboard");
            }}
          >
            Open Leaderboard &amp; Model Picker
          </a>
          <a
            href="/tpl1"
            className="btn"
            onClick={(e) => {
              e.preventDefault();
              navigate("/tpl1");
            }}
          >
            Launch Live TPL-1 Playground
          </a>
          <a
            href="/crystallization"
            className="btn"
            onClick={(e) => {
              e.preventDefault();
              navigate("/crystallization");
            }}
          >
            Crystallization Lab
          </a>
        </div>
      </section>

      <section className="kpi-grid" aria-label="Headline benchmark metrics">
        <div className="kpi-card accent">
          <span className="kpi-label">standard-v1 Matrix</span>
          <span className="kpi-value">
            {LAUNCH_MATRIX.covered_models}/{LAUNCH_MATRIX.total_models}
          </span>
          <span className="kpi-sub">CN / US / EU checkpoints covered</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">Verified Runs</span>
          <span className="kpi-value">{INDEX.record_count}</span>
          <span className="kpi-sub">
            {INDEX.sealed_paired_count} sealed · {INDEX.verified_receipt_count}{" "}
            Ring-0 · {INDEX.dev_screening_count} dev
          </span>
        </div>
        <div className="kpi-card accent">
          <span className="kpi-label">Pareto Frontier</span>
          <span className="kpi-value">{INDEX.pareto_frontier_ids.length}</span>
          <span className="kpi-sub">accuracy gain (delta_pts) vs. TV drift</span>
        </div>
        <div className="kpi-card ok">
          <span className="kpi-label">Certified Promoted</span>
          <span className="kpi-value">{PROMOTED_COUNT}</span>
          <span className="kpi-sub">
            <code>promote: true</code> across tracks
          </span>
        </div>
        <div className="kpi-card warn">
          <span className="kpi-label">Crystallization Gaps</span>
          <span className="kpi-value">{CRYSTALLIZATION_GAPS.length}</span>
          <span className="kpi-sub">Same-family Base vs Instruct pairs</span>
        </div>
      </section>

      <div className="filter-bar" role="region" aria-label="Frontier filters">
        <div className="chip-group" aria-label="Track filter">
          {["ALL", "standard-v1", "open-v1"].map((t) => (
            <button
              key={t}
              type="button"
              className={`chip${trackFilter === t ? " active" : ""}`}
              onClick={() => setTrackFilter(t)}
            >
              {t === "ALL" ? "All Tracks" : t}
            </button>
          ))}
        </div>
        <span className="filter-divider" />
        <div className="chip-group" aria-label="Region filter">
          {["ALL", "CN", "US", "EU"].map((reg) => (
            <button
              key={reg}
              type="button"
              className={`chip${regionFilter === reg ? " active" : ""}`}
              onClick={() => setRegionFilter(reg)}
            >
              {reg === "ALL" ? "All Regions" : reg}
            </button>
          ))}
        </div>
        <span className="filter-divider" />
        <div className="chip-group" aria-label="Quant format filter">
          {["ALL", "bf16", "mxfp4", "modelopt"].map((q) => (
            <button
              key={q}
              type="button"
              className={`chip${quantFilter === q ? " active" : ""}`}
              onClick={() => setQuantFilter(q)}
            >
              {q === "ALL" ? "All Quant" : q}
            </button>
          ))}
        </div>
        <span className="filter-divider" />
        <button
          type="button"
          className={`chip${promotedOnly ? " active" : ""}`}
          onClick={() => setPromotedOnly((v) => !v)}
        >
          Promoted Only
        </button>
        <span
          className="mono tnum"
          style={{ marginLeft: "auto", fontSize: 12, color: "var(--ink-3)" }}
        >
          {filteredRecords.length} / {RECORDS.length} runs
        </span>
      </div>

      <section className="chart-grid">
        <div className="panel">
          <div className="panel-head">
            <div>
              <h2 className="panel-title">Malleability Frontier</h2>
              <div className="panel-sub">
                Paired gain (pts) vs. TV drift (256 TPL-1 / 512 SQL anchors) · Click any specimen
              </div>
            </div>
            <span className="badge badge-pareto">
              {paretoRecords.length} Pareto
            </span>
          </div>
          <div className="panel-body">
            <FrontierChart
              records={filteredRecords}
              onSelectModel={(slug) => navigate(`/models/${slug}`)}
            />
          </div>
        </div>

        <div className="panel">
          <div className="panel-head">
            <div>
              <h2 className="panel-title">Scaling Curve (tpl1_novel_dsl)</h2>
              <div className="panel-sub">
                Parameter count (log scale) vs. Error Reduction Ratio (ERR)
              </div>
            </div>
            <span className="badge">n = 500 paired</span>
          </div>
          <div className="panel-body">
            <ScalingChart
              records={filteredRecords}
              onSelectModel={(slug) => navigate(`/models/${slug}`)}
            />
          </div>
        </div>
      </section>

      <div className="section-header">
        <h2 className="section-title">Four Key Metallurgical Findings</h2>
        <span className="section-sub">
          Derived directly from canonical <code>runs/suite-v1</code> records
        </span>
      </div>

      <section className="findings-grid">
        <article className="finding-card">
          <span className="finding-tag">Finding 01 · open-v1 KL-Guard Rescue</span>
          <h3 className="finding-title">
            KL-guard recovers higher malleability and flips vetoed runs to promoted
          </h3>
          <p className="finding-body">
            In <code>standard-v1</code>, <code>Qwen3-8B</code> hit{" "}
            <strong className="tnum">
              {fmtNum(qwen8Std?.record.malleability_per_tv, 1)}*
            </strong>{" "}
            pts/TV but tripped the KL gate (
            <code className="tnum">{fmtNum(qwen8Std?.record.kl_vs_base, 4)}</code>
            ). Under <code>open-v1</code> KL-guard, it jumped to{" "}
            <strong className="tnum">
              {fmtNum(qwen8Open?.record.malleability_per_tv, 1)}
            </strong>{" "}
            pts/TV with certified promotion. <code>gemma-4-E4B-it</code> also
            cleared both gates at{" "}
            <strong className="tnum">
              {fmtPct(gemmaE4bItOpen?.record.error_reduction_ratio, 1)} ERR
            </strong>
            .
          </p>
          <div className="finding-metrics">
            <span className="metric-pill">
              Qwen3-8B: {fmtNum(qwen8Std?.record.malleability_per_tv, 1)}* →{" "}
              {fmtNum(qwen8Open?.record.malleability_per_tv, 1)}
            </span>
            <span className="metric-pill">
              gemma-4-E4B-it: {fmtPct(gemmaE4bItOpen?.record.error_reduction_ratio, 1)} ERR (promote)
            </span>
          </div>
        </article>

        <article className="finding-card">
          <span className="finding-tag">Finding 02 · LR-Forgiveness Split</span>
          <h3 className="finding-title">
            Step-size sensitivity separates recoverable drift from structural collapse
          </h3>
          <p className="finding-body">
            Lowering LR to <code>2e-5</code> flipped{" "}
            <code>Ministral-3-3B-Instruct-2512</code> from catastrophic
            regression to a certified promoter, whereas{" "}
            <code>Olmo-3-1025-7B</code> collapsed identically even at tiny KL
            movement — showing non-malleability beyond step-size tuning.
          </p>
          <div className="finding-metrics">
            <span className="metric-pill">
              Ministral-3-3B: {fmtSigned(min3Std?.record.delta_pts, 1)} →{" "}
              {fmtSigned(min3Open?.record.delta_pts, 1)} pts
            </span>
            <span className="metric-pill">
              Olmo-3-7B (2e-5): {fmtSigned(olmoOpen?.record.delta_pts, 1)} pts @ KL=
              {fmtNum(olmoOpen?.record.kl_vs_base, 4)}
            </span>
          </div>
        </article>

        <article className="finding-card">
          <span className="finding-tag">Finding 03 · Crystallization Regimes</span>
          <h3 className="finding-title">
            Base vs. Instruct pairs split into three distinct metallurgical regimes
          </h3>
          <p className="finding-body">
            Across 7 matched pairs: (a) <strong>Scaffolded Instruct</strong>{" "}
            gains massively over Base (<code>gemma-4-e4b</code>,{" "}
            <code>Apertus-8B</code>), (b) <strong>Crystallized Instruct</strong>{" "}
            freezes while Base learns (<code>SmolLM3-3B</code>), and (c){" "}
            <strong>Dual Saturation</strong> where both halves hit 100% ERR or
            both stall at 0%.
          </p>
          <div className="finding-metrics">
            <span className="metric-pill">
              gemma-4-e4b: {fmtSigned((gapGemma?.crystallization_gap ?? 0) * 100, 1)}%
            </span>
            <span className="metric-pill">
              Apertus-8B: {fmtSigned((gapApertus?.crystallization_gap ?? 0) * 100, 1)}%
            </span>
            <span className="metric-pill">
              SmolLM3-3B: {fmtSigned((gapSmol?.crystallization_gap ?? 0) * 100, 1)}%
            </span>
          </div>
        </article>

        <article className="finding-card">
          <span className="finding-tag">Finding 04 · 3× Gemma 4 Base Cliff</span>
          <h3 className="finding-title">
            Uninstructed Gemma 4 leaps from near-floor to full saturation between 4B and 12B
          </h3>
          <p className="finding-body">
            Scaling the uninstructed Gemma 4 base checkpoint 3× eliminates the
            plasticity bottleneck entirely on zero-contamination{" "}
            <code>tpl1_novel_dsl</code>: the E4B base barely moves while the
            12B base solves every held-out task cleanly (though tripping the KL
            gate in <code>standard-v1</code>).
          </p>
          <div className="finding-metrics">
            <span className="metric-pill">
              gemma-4-E4B (base): {fmtPct(gemmaE4bBase?.record.error_reduction_ratio, 1)} ERR
            </span>
            <span className="metric-pill">
              gemma-4-12B (base): {fmtPct(gemma12bBase?.record.error_reduction_ratio, 1)} ERR
            </span>
          </div>
        </article>
      </section>

      <div className="section-header">
        <div>
          <h2 className="section-title">Current Pareto Frontier Champions</h2>
          <div className="section-sub">
            Certified <code>promote: true</code> runs on the{" "}
            <code>delta_pts</code> vs. <code>tv_vs_base</code> Pareto frontier.
            Rejected/vetoed points (such as{" "}
            <code>Ministral-3-8B-Instruct-2512</code>,{" "}
            <code>TV 0.0714 &gt; 0.068</code>, <code>promote: false</code>) are
            excluded from champions.
          </div>
        </div>
        <a
          href="/leaderboard"
          onClick={(e) => {
            e.preventDefault();
            navigate("/leaderboard");
          }}
        >
          View all {RECORDS.length} runs →
        </a>
      </div>

      <div className="panel">
        <div className="table-scroll">
          <table className="data-table">
            <thead>
              <tr>
                <th>Model</th>
                <th>Track</th>
                <th>Task</th>
                <th className="num-col">Base → Cand</th>
                <th className="num-col">Gain</th>
                <th className="num-col">ERR</th>
                <th className="num-col">TV / KL</th>
                <th className="num-col">Malleability</th>
                <th>Verdict</th>
                <th>Grade</th>
              </tr>
            </thead>
            <tbody>
              {paretoRecords.map((er) => (
                <tr key={er.id}>
                  <td>
                    <a
                      href={`/models/${modelToSlug(er.record.model)}`}
                      style={{ fontWeight: 700 }}
                      onClick={(e) => {
                        e.preventDefault();
                        navigate(`/models/${modelToSlug(er.record.model)}`);
                      }}
                    >
                      {shortModelName(er.record.model)}
                    </a>{" "}
                    <span className="badge badge-pareto">Pareto</span>
                  </td>
                  <td>
                    <span className="badge">{er.record.track ?? "—"}</span>
                  </td>
                  <td className="mono">{er.record.task}</td>
                  <td className="num-col">
                    {fmtPct(er.record.base_accuracy, 1)} →{" "}
                    {fmtPct(er.record.cand_accuracy, 1)}
                  </td>
                  <td className="num-col pos">
                    {fmtSigned(er.record.delta_pts)}
                  </td>
                  <td className="num-col">
                    {fmtPct(er.record.error_reduction_ratio, 1)}
                  </td>
                  <td className="num-col">
                    {fmtNum(er.record.tv_vs_base, 4)} /{" "}
                    {fmtNum(er.record.kl_vs_base, 4)}
                  </td>
                  <td className="num-col">
                    <strong>{fmtNum(er.record.malleability_per_tv, 1)}</strong>
                  </td>
                  <td>
                    <VerdictBadge record={er.record} />
                  </td>
                  <td>
                    <GradeBadge grade={er.malleability_grade} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
