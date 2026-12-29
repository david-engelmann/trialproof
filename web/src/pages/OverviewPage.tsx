import { useMemo, useState } from "react";
import { EditorialFindings } from "../components/EditorialFindings";
import { FrontierChart } from "../components/FrontierChart";
import { HeroSpectrumCard } from "../components/HeroSpectrumCard";
import { InlineTpl1Teaser } from "../components/InlineTpl1Teaser";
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
  RECORDS,
  resolveQuantFormat,
  shortModelName,
} from "../lib/data";
import { getGateVerdict } from "../lib/picker";
import type { EnrichedRecord } from "../lib/types";

interface OverviewPageProps {
  navigate: (to: string) => void;
}

function dotColorFor(er: EnrichedRecord): string {
  if (er.on_pareto_frontier && er.record.paired_stats?.promote === true) {
    return "var(--accent)";
  }
  const v = getGateVerdict(er.record).kind;
  if (v === "promoted") return "var(--ok)";
  if (v === "kl_veto" || v === "gate_veto") return "var(--warn)";
  if (v === "tv_veto" || v === "rejected") return "var(--bad)";
  return "var(--ink-3)";
}

export function OverviewPage({ navigate }: OverviewPageProps) {
  const [trackFilter, setTrackFilter] = useState<string>("ALL");
  const [regionFilter, setRegionFilter] = useState<string>("ALL");
  const [quantFilter, setQuantFilter] = useState<string>("ALL");
  const [promotedOnly, setPromotedOnly] = useState<boolean>(false);
  const [search, setSearch] = useState<string>("");
  const [activeId, setActiveId] = useState<string | null>(null);

  const filteredRecords = useMemo(() => {
    const q = search.trim().toLowerCase();
    return RECORDS.filter((er) => {
      const r = er.record;
      if (trackFilter !== "ALL" && r.track !== trackFilter) return false;
      if (regionFilter !== "ALL" && (r.region ?? "") !== regionFilter) return false;
      if (quantFilter !== "ALL") {
        const qf = resolveQuantFormat(r.model, r.quant_format).toLowerCase();
        if (qf !== quantFilter.toLowerCase()) return false;
      }
      if (promotedOnly && r.paired_stats?.promote !== true) return false;
      if (q) {
        const hay = `${r.model} ${r.task} ${r.track ?? ""} ${r.region ?? ""} ${er.id}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }, [trackFilter, regionFilter, quantFilter, promotedOnly, search]);

  const rankedFiltered = useMemo(() => {
    return filteredRecords
      .slice()
      .sort(
        (a, b) =>
          (b.record.malleability_per_tv ?? -1e9) -
          (a.record.malleability_per_tv ?? -1e9)
      );
  }, [filteredRecords]);

  // Single canonical definition shared by KPI, chart badge, and Champions table
  const paretoRecords = useMemo(
    () =>
      RECORDS.filter(
        (er) => er.on_pareto_frontier && er.record.paired_stats?.promote === true
      ).sort(
        (a, b) =>
          (b.record.malleability_per_tv ?? 0) -
          (a.record.malleability_per_tv ?? 0)
      ),
    []
  );

  const filteredParetoCount = useMemo(
    () =>
      filteredRecords.filter(
        (er) => er.on_pareto_frontier && er.record.paired_stats?.promote === true
      ).length,
    [filteredRecords]
  );

  return (
    <div>
      {/* Flagship 2-column Hero (fits cleanly above 1440×900 fold) */}
      <section className="landing-hero">
        <div className="hero-contours" aria-hidden="true">
          <svg viewBox="0 0 1200 520" fill="none" preserveAspectRatio="xMidYMid slice">
            <path
              d="M-40 380C180 300 320 430 560 340C800 250 960 360 1260 220"
              stroke="var(--hero-stroke)"
              strokeWidth="1.2"
            />
            <path
              d="M-40 330C210 240 350 380 590 285C830 190 980 305 1260 165"
              stroke="var(--hero-stroke-2)"
              strokeWidth="1.1"
            />
            <path
              d="M-40 275C230 185 390 325 620 230C850 135 1010 250 1260 115"
              stroke="var(--hero-stroke)"
              strokeWidth="1"
            />
            <path
              d="M-40 430C190 355 360 470 610 390C860 310 1000 410 1260 280"
              stroke="var(--hero-stroke-2)"
              strokeWidth="1"
            />
            <circle cx="940" cy="140" r="190" stroke="var(--hero-stroke)" strokeWidth="0.8" strokeDasharray="3 6" />
          </svg>
        </div>

        <div className="hero-left">
          <span className="eyebrow">
            <span className="eyebrow-dot" />
            Suite v1 · {INDEX.record_count} Paired Runs
          </span>

          <h1 className="hero-title">
            How do open-weight models{" "}
            <span className="hero-title-gradient">bend under RL?</span>
          </h1>

          <p className="hero-pitch">
            Static leaderboards measure where checkpoints start.{" "}
            <strong>trialproof</strong> pairs every Pre-RL Base against its
            Post-RL twin across 256 TPL-1 / 512 SQL anchors with KL/TV drift
            gates, grading real trainability. Runs use deterministic{" "}
            <code>suite-v1</code> 5-test grading (<code>tpl1-v2</code> adds
            branch-and-boundary coverage).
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
              Explore Leaderboard →
            </a>
            <a
              href="/tpl1"
              className="btn"
              onClick={(e) => {
                e.preventDefault();
                navigate("/tpl1");
              }}
            >
              Try TPL-1 Lab
            </a>
          </div>

          <div className="hero-stats" aria-label="Headline benchmark counts">
            <div className="hero-stat">
              <span className="hero-stat-val">{INDEX.record_count}</span>
              <span className="hero-stat-lbl">Paired runs</span>
            </div>
            <div className="hero-stat">
              <span className="hero-stat-val">{LAUNCH_MATRIX.covered_models}</span>
              <span className="hero-stat-lbl">Open models</span>
            </div>
            <div className="hero-stat">
              <span className="hero-stat-val accent">{PROMOTED_COUNT}</span>
              <span className="hero-stat-lbl">Promoted runs</span>
            </div>
          </div>
        </div>

        <HeroSpectrumCard navigate={navigate} />
      </section>

      {/* Compact Archive KPI Strip (100% consistent Certified Pareto count!) */}
      <section className="kpi-grid" aria-label="Suite archive summary">
        <div className="kpi-card accent">
          <span className="kpi-label">standard-v1 Matrix</span>
          <span className="kpi-value">
            {LAUNCH_MATRIX.covered_models}/{LAUNCH_MATRIX.total_models}
          </span>
          <span className="kpi-sub">CN / US / EU checkpoints covered</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">Verified Archive</span>
          <span className="kpi-value">{INDEX.record_count}</span>
          <span className="kpi-sub">
            {INDEX.sealed_paired_count} sealed · {INDEX.verified_receipt_count}{" "}
            Ring-0 · {INDEX.dev_screening_count} dev
          </span>
        </div>
        <div className="kpi-card accent">
          <span className="kpi-label">Certified Pareto</span>
          <span className="kpi-value">{paretoRecords.length}</span>
          <span className="kpi-sub">
            <code>delta_pts</code> vs <code>tv_vs_base</code> (promoted)
          </span>
        </div>
        <div className="kpi-card ok">
          <span className="kpi-label">Promoted Runs</span>
          <span className="kpi-value">{PROMOTED_COUNT}</span>
          <span className="kpi-sub">
            <code>promote: true</code> across tracks
          </span>
        </div>
        <div className="kpi-card warn">
          <span className="kpi-label">Crystallization Pairs</span>
          <span className="kpi-value">{CRYSTALLIZATION_GAPS.length}</span>
          <span className="kpi-sub">Same-family Base vs. Instruct</span>
        </div>
      </section>

      {/* Editorial Study Findings */}
      <div className="section-header">
        <div>
          <div className="section-kicker">Key Findings</div>
          <h2 className="section-title">What changes when we train open weights</h2>
          <div className="section-sub">
            Four metallurgical results computed directly from canonical{" "}
            <code>runs/suite-v1</code> records.
          </div>
        </div>
        <a
          href="/crystallization"
          className="btn btn-sm"
          onClick={(e) => {
            e.preventDefault();
            navigate("/crystallization");
          }}
        >
          Crystallization Lab →
        </a>
      </div>

      <EditorialFindings />

      {/* Interactive Explorer */}
      <div className="section-header">
        <div>
          <div className="section-kicker">Interactive Explorer</div>
          <h2 className="section-title">Malleability Frontier &amp; Scaling Curve</h2>
          <div className="section-sub">
            Hover any run in the scatter or rank list to cross-highlight. Click to open its full checkpoint profile.
          </div>
        </div>
        <span className="badge badge-pareto">
          {filteredParetoCount} Certified Pareto
        </span>
      </div>

      <div className="filter-bar" role="region" aria-label="Explorer filters">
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
          className={`chip-standalone${promotedOnly ? " active" : ""}`}
          onClick={() => setPromotedOnly((v) => !v)}
        >
          Promoted only
        </button>
        <input
          type="search"
          className="input"
          placeholder="Search model or task…"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ minWidth: 165, flex: "1 1 165px", maxWidth: 230 }}
          aria-label="Search runs"
        />
        <span
          className="mono tnum"
          style={{ marginLeft: "auto", fontSize: 11.5, color: "var(--ink-3)", whiteSpace: "nowrap" }}
        >
          {filteredRecords.length} / {RECORDS.length}
        </span>
      </div>

      {/* Frontier Scatter + Synchronized 320px Rank List */}
      <section className="panel" style={{ marginBottom: 16 }}>
        <div className="panel-head">
          <div>
            <h3 className="panel-title">Malleability Frontier</h3>
            <div className="panel-sub">
              Paired gain (<code>delta_pts</code>) vs. TV drift (<code>256 TPL-1 / 512 SQL anchors</code>)
            </div>
          </div>
          <span className="badge badge-pareto">
            {filteredParetoCount} Certified Pareto · {PROMOTED_COUNT} Promoted total
          </span>
        </div>
        <div className="explorer-split">
          <div className="explorer-chart-pane">
            <FrontierChart
              records={filteredRecords}
              onSelectModel={(slug) => navigate(`/models/${slug}`)}
              activeId={activeId}
              onActiveIdChange={setActiveId}
            />
          </div>
          <aside className="explorer-rank-pane" aria-label="Synchronized rank list">
            <div className="rank-pane-head">
              <span>Ranked by Δ/TV</span>
              <span>{rankedFiltered.length} runs</span>
            </div>
            <div className="rank-list">
              {rankedFiltered.map((er) => {
                const r = er.record;
                const cert =
                  er.on_pareto_frontier && r.paired_stats?.promote === true;
                return (
                  <button
                    key={er.id}
                    type="button"
                    className={`rank-row${activeId === er.id ? " active" : ""}`}
                    onMouseEnter={() => setActiveId(er.id)}
                    onMouseLeave={() => setActiveId(null)}
                    onClick={() => navigate(`/models/${modelToSlug(r.model)}`)}
                  >
                    <span
                      className="rank-dot"
                      style={{ background: dotColorFor(er) }}
                    />
                    <span className="rank-main">
                      <span className="rank-name">
                        {shortModelName(r.model)}
                        {cert && (
                          <span style={{ color: "var(--accent)", fontSize: 11 }}>★</span>
                        )}
                      </span>
                      <span className="rank-sub">
                        {r.task} · {r.track ?? "—"}
                      </span>
                    </span>
                    <span className="rank-val">
                      <div
                        className={`rank-gain ${
                          r.delta_pts > 0 ? "pos" : r.delta_pts < 0 ? "neg" : ""
                        }`}
                      >
                        {fmtSigned(r.delta_pts, 1)}
                      </div>
                      <div className="rank-tv">
                        TV {fmtNum(r.tv_vs_base, 3)}
                      </div>
                    </span>
                  </button>
                );
              })}
              {rankedFiltered.length === 0 && (
                <div
                  style={{
                    padding: 20,
                    fontSize: 12.5,
                    color: "var(--ink-3)",
                    textAlign: "center",
                  }}
                >
                  No runs match the current filters.
                </div>
              )}
            </div>
          </aside>
        </div>
      </section>

      {/* Full-width Collision-Free Scaling Curve */}
      <section className="panel" style={{ marginBottom: 16 }}>
        <div className="panel-head">
          <div>
            <h3 className="panel-title">Scaling Curve (tpl1_novel_dsl / v2)</h3>
            <div className="panel-sub">
              Parameter count (log scale) vs. Error Reduction Ratio (ERR) · Every clustered 0% / 100% run is distinctly offset and hoverable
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
      </section>

      {/* Certified Pareto Champions Table */}
      <div className="section-header">
        <div>
          <div className="section-kicker">Frontier Champions</div>
          <h2 className="section-title">
            Certified Pareto Frontier ({paretoRecords.length})
          </h2>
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
          className="btn btn-sm"
          onClick={(e) => {
            e.preventDefault();
            navigate("/leaderboard");
          }}
        >
          View all {RECORDS.length} runs →
        </a>
      </div>

      <div className="panel" style={{ marginBottom: 32 }}>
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
                <th className="num-col">Δ / TV</th>
                <th>Verdict</th>
                <th>Grade</th>
              </tr>
            </thead>
            <tbody>
              {paretoRecords.map((er) => {
                const slug = modelToSlug(er.record.model);
                return (
                  <tr
                    key={er.id}
                    className="clickable-row"
                    onClick={() => navigate(`/models/${slug}`)}
                  >
                    <td>
                      <a
                        href={`/models/${slug}`}
                        style={{ fontWeight: 720 }}
                        onClick={(e) => {
                          e.preventDefault();
                          e.stopPropagation();
                          navigate(`/models/${slug}`);
                        }}
                      >
                        {shortModelName(er.record.model)}
                      </a>{" "}
                      <span className="badge badge-pareto">★ Pareto</span>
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
                );
              })}
            </tbody>
          </table>
        </div>
      </div>

      {/* Inline Live TPL-1 Playground Teaser */}
      <div className="section-header">
        <div>
          <div className="section-kicker">Interactive DSL</div>
          <h2 className="section-title">Evaluate a TPL-1 rule in your browser</h2>
          <div className="section-sub">
            Zero server calls — exact <code>BigInt</code> port of the Rust{" "}
            <code>tpl1_novel_dsl</code> verifier.
          </div>
        </div>
      </div>

      <InlineTpl1Teaser navigate={navigate} />
    </div>
  );
}
