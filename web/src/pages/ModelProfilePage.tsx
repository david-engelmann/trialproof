import { useState } from "react";
import { GradeBadge, QuantBadge, RegionBadge, VerdictBadge } from "../components/VerdictBadge";
import {
  fmtEValue,
  fmtNum,
  fmtPct,
  fmtPValue,
  fmtSigned,
  fmtTierLabel,
  hasTier3Caveat,
  MODEL_BY_SLUG,
  MODEL_DIRECTORY,
  modelToSlug,
  RECORD_BY_ID,
  shortModelName,
} from "../lib/data";
import { KL_GATE_MAX, TV_GATE_MAX } from "../lib/picker";

interface ModelProfilePageProps {
  slug: string;
  navigate: (to: string) => void;
}

export function ModelProfilePage({ slug, navigate }: ModelProfilePageProps) {
  const entry = MODEL_BY_SLUG.get(slug);
  const [selectedRunId, setSelectedRunId] = useState<string>("");
  const [showRawJson, setShowRawJson] = useState<boolean>(false);

  if (!entry) {
    return (
      <div className="panel" style={{ padding: 28 }}>
        <h1 className="page-title" style={{ fontSize: 26 }}>
          Checkpoint not found
        </h1>
        <p className="page-lead" style={{ marginTop: 8 }}>
          No profile exists for slug <code>{slug}</code>.
        </p>
        <div className="hero-actions" style={{ marginTop: 16 }}>
          <a
            href="/leaderboard"
            className="btn btn-primary"
            onClick={(e) => {
              e.preventDefault();
              navigate("/leaderboard");
            }}
          >
            Back to Leaderboard
          </a>
        </div>
        <div style={{ marginTop: 20, display: "flex", flexWrap: "wrap", gap: 6 }}>
          {MODEL_DIRECTORY.map((m) => (
            <button
              key={m.slug}
              type="button"
              className="chip"
              onClick={() => navigate(`/models/${m.slug}`)}
            >
              {shortModelName(m.model)}
            </button>
          ))}
        </div>
      </div>
    );
  }

  const activeRun =
    entry.runs.find((r) => r.id === selectedRunId) ?? entry.bestRun ?? null;
  const r = activeRun?.record ?? null;

  const pinskerBound =
    r?.kl_vs_base != null ? Math.sqrt(Math.max(0, r.kl_vs_base) / 2) : null;
  const tvRatio =
    r?.tv_vs_base != null && pinskerBound && pinskerBound > 0
      ? Math.min(100, (r.tv_vs_base / pinskerBound) * 100)
      : 0;

  const handleDownloadJson = () => {
    if (!activeRun) return;
    const blob = new Blob([JSON.stringify(activeRun.record, null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${activeRun.id}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const twinBase = entry.gap ? RECORD_BY_ID.get(entry.gap.base_run_id) : null;
  const twinInst = entry.gap ? RECORD_BY_ID.get(entry.gap.instruct_run_id) : null;

  return (
    <div>
      <div style={{ marginBottom: 14 }}>
        <a
          href="/leaderboard"
          className="mono"
          style={{ fontSize: 12.5 }}
          onClick={(e) => {
            e.preventDefault();
            navigate("/leaderboard");
          }}
        >
          ← Back to Leaderboard
        </a>
      </div>

      <section className="hero">
        <div style={{ display: "flex", flexWrap: "wrap", gap: 6, alignItems: "center" }}>
          <RegionBadge region={entry.region} />
          <QuantBadge quant={entry.quantFormat} />
          <span className="badge">{entry.license}</span>
          <span className="badge">{entry.paramsB}B params</span>
          <span className="badge">{entry.vramGb} GB VRAM</span>
          <span className="badge">{entry.spec?.variant ?? "checkpoint"}</span>
          {activeRun?.on_pareto_frontier && r?.paired_stats?.promote === true && (
            <span className="badge badge-pareto">★ Certified Pareto</span>
          )}
        </div>
        <h1 className="page-title">{entry.model}</h1>
        <p className="page-lead">
          {entry.spec?.lab ?? "Open-Weight Lab"} ·{" "}
          {fmtTierLabel(entry.spec?.tier_class ?? r?.tier_class)}
          {entry.spec?.notes ? ` — ${entry.spec.notes}` : ""}
        </p>

        {hasTier3Caveat(entry.model) && (
          <div className="callout warn">
            {entry.model.toLowerCase() === "openai/gpt-oss-20b" ? (
              <>
                <strong>Harness Note (Tier 3 · gpt-oss-20b):</strong> Only the
                first <code>standard-v1</code> run (<code>0.0% → 0.0%</code>)
                used the pre-Harmony <code>tpl1-v1</code> parser. The{" "}
                <code>open-v1</code> run (<code>4.2% → 53.4%</code>,{" "}
                <code>promote: true</code>) used the Harmony{" "}
                <code>tpl1-strict-v2</code> parser.
              </>
            ) : (
              <>
                <strong>Harness Caveat (Tier 3 · pre-Harmony tpl1-v1):</strong>{" "}
                Recorded <code>standard-v1</code> runs for{" "}
                <code>{entry.model}</code> reflect pre-Harmony{" "}
                <code>tpl1-v1</code> formatting evaluations and should be
                interpreted with that harness caveat.
              </>
            )}
          </div>
        )}
      </section>

      {entry.runs.length > 1 && (
        <div className="filter-bar">
          <span className="mono" style={{ fontSize: 11, fontWeight: 700, color: "var(--ink-3)" }}>
            RECORDED RUNS ({entry.runs.length}):
          </span>
          <div className="chip-group">
            {entry.runs.map((run) => (
              <button
                key={run.id}
                type="button"
                className={`chip${activeRun?.id === run.id ? " active" : ""}`}
                onClick={() => setSelectedRunId(run.id)}
              >
                {run.record.task} · {run.record.track ?? "—"} ({run.record.regime ?? "rlvr"})
              </button>
            ))}
          </div>
        </div>
      )}

      {!activeRun || !r ? (
        <div className="callout">
          No verified evaluation records are attached to this checkpoint yet.
        </div>
      ) : (
        <>
          <section className="stat-grid" style={{ marginBottom: 16 }}>
            <div className="kpi-card accent">
              <span className="kpi-label">Malleability (Δ/TV)</span>
              <span className="kpi-value">
                {fmtNum(r.malleability_per_tv, 1)}
              </span>
              <span className="kpi-sub">
                Grade <GradeBadge grade={activeRun.malleability_grade} />
              </span>
            </div>
            <div className="kpi-card ok">
              <span className="kpi-label">Paired Gain</span>
              <span className="kpi-value">{fmtSigned(r.delta_pts)} pts</span>
              <span className="kpi-sub">
                ERR {fmtPct(r.error_reduction_ratio, 1)} (n={r.n})
              </span>
            </div>
            <div className="kpi-card">
              <span className="kpi-label">Gate Verdict</span>
              <span className="kpi-value" style={{ fontSize: 20 }}>
                <VerdictBadge record={r} />
              </span>
              <span className="kpi-sub mono">
                {r.track ?? "—"} · {r.split}
              </span>
            </div>
            <div className="kpi-card">
              <span className="kpi-label">Throughput</span>
              <span className="kpi-value">
                {fmtNum(r.cand_tokens_per_s, 1)}
              </span>
              <span className="kpi-sub">
                tok/s (base {fmtNum(r.base_tokens_per_s, 1)})
              </span>
            </div>
          </section>

          <section className="two-col" style={{ marginBottom: 16 }}>
            <div className="panel">
              <div className="panel-head">
                <h2 className="panel-title">Base → Post-RL Accuracy</h2>
                <span className="mono" style={{ fontSize: 11.5, color: "var(--ink-3)" }}>
                  {r.task}
                </span>
              </div>
              <div className="panel-body" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
                <div className="bar-row">
                  <span className="mono">Base (Pre-RL)</span>
                  <div className="gauge-track">
                    <div
                      className="gauge-fill"
                      style={{
                        width: `${Math.max(1, r.base_accuracy * 100)}%`,
                        background: "var(--ink-3)",
                      }}
                    />
                  </div>
                  <span className="num-col">{fmtPct(r.base_accuracy, 2)}</span>
                </div>
                <div className="bar-row">
                  <span className="mono">Post-RL Cand</span>
                  <div className="gauge-track">
                    <div
                      className="gauge-fill"
                      style={{
                        width: `${Math.max(1, r.cand_accuracy * 100)}%`,
                        background:
                          r.delta_pts > 0
                            ? "var(--ok)"
                            : r.delta_pts < 0
                              ? "var(--bad)"
                              : "var(--ink-3)",
                      }}
                    />
                  </div>
                  <span className="num-col">{fmtPct(r.cand_accuracy, 2)}</span>
                </div>
                <div
                  className="mono tnum"
                  style={{ fontSize: 11.5, color: "var(--ink-3)", display: "flex", flexWrap: "wrap", gap: 12 }}
                >
                  <span>
                    Base CI95: [{fmtPct(activeRun.base_ci95[0], 1)}, {fmtPct(activeRun.base_ci95[1], 1)}]
                  </span>
                  <span>
                    Cand CI95: [{fmtPct(activeRun.cand_ci95[0], 1)}, {fmtPct(activeRun.cand_ci95[1], 1)}]
                  </span>
                </div>
              </div>
            </div>

            <div className="panel">
              <div className="panel-head">
                <h2 className="panel-title">Pinsker Looseness &amp; Drift Gates</h2>
                <span className="mono" style={{ fontSize: 11.5, color: "var(--ink-3)" }}>
                  TV ≤ √(KL / 2)
                </span>
              </div>
              <div className="panel-body" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
                <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12.5 }} className="tnum">
                  <span>
                    Measured TV: <strong>{fmtNum(r.tv_vs_base, 4)}</strong>
                  </span>
                  <span>
                    Pinsker bound √(KL/2):{" "}
                    <strong>{fmtNum(pinskerBound, 4)}</strong>
                  </span>
                </div>
                <div className="gauge-track" title="Measured TV as % of Pinsker upper bound">
                  <div
                    className="gauge-fill"
                    style={{
                      width: `${tvRatio}%`,
                      background: "var(--accent)",
                    }}
                  />
                </div>
                <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
                  <span
                    className={`badge ${
                      r.kl_vs_base != null && r.kl_vs_base <= KL_GATE_MAX
                        ? "badge-promoted"
                        : "badge-kl"
                    }`}
                  >
                    KL {fmtNum(r.kl_vs_base, 4)} / ≤ {KL_GATE_MAX}
                  </span>
                  <span
                    className={`badge ${
                      r.tv_vs_base != null && r.tv_vs_base <= TV_GATE_MAX
                        ? "badge-promoted"
                        : "badge-tv"
                    }`}
                  >
                    TV {fmtNum(r.tv_vs_base, 4)} / ≤ {TV_GATE_MAX}
                  </span>
                  <span className="badge">
                    Pinsker looseness: {fmtNum(r.pinsker_looseness_x, 2)}×
                  </span>
                </div>
              </div>
            </div>
          </section>

          <section className="two-col" style={{ marginBottom: 16 }}>
            <div className="panel">
              <div className="panel-head">
                <h2 className="panel-title">Paired Statistical Evidence</h2>
                <span className="mono" style={{ fontSize: 11, color: "var(--ink-3)" }}>
                  {activeRun.tier}
                </span>
              </div>
              <div className="panel-body">
                <div className="table-scroll">
                  <table className="data-table">
                    <tbody>
                      <tr>
                        <td>Discordant W / L</td>
                        <td className="num-col">
                          {r.paired_stats?.discordant_gain ?? "—"} /{" "}
                          {r.paired_stats?.discordant_loss ?? "—"}
                        </td>
                      </tr>
                      <tr>
                        <td>Paired z-score</td>
                        <td className="num-col">
                          {fmtNum(r.paired_stats?.z ?? activeRun.recomputed_z, 2)}
                        </td>
                      </tr>
                      <tr>
                        <td>Exact McNemar p</td>
                        <td className="num-col">
                          {fmtPValue(
                            r.paired_stats?.mcnemar_p ??
                              activeRun.recomputed_mcnemar_p
                          )}
                        </td>
                      </tr>
                      <tr>
                        <td>Anytime e-value</td>
                        <td className="num-col">
                          {fmtEValue(
                            r.paired_stats?.e_value ??
                              activeRun.recomputed_e_value
                          )}
                        </td>
                      </tr>
                      <tr>
                        <td>Recorded promote flag</td>
                        <td className="num-col">
                          {r.paired_stats?.promote === true
                            ? "true"
                            : r.paired_stats?.promote === false
                              ? "false"
                              : "null (unrecorded)"}
                        </td>
                      </tr>
                      {r.notes && (
                        <tr>
                          <td>Notes</td>
                          <td style={{ fontSize: 12, color: "var(--ink-2)" }}>
                            {r.notes}
                          </td>
                        </tr>
                      )}
                    </tbody>
                  </table>
                </div>
              </div>
            </div>

            <div className="panel">
              <div className="panel-head">
                <h2 className="panel-title">Crystallization Gap Twin</h2>
                <a
                  href="/crystallization"
                  style={{ fontSize: 12 }}
                  onClick={(e) => {
                    e.preventDefault();
                    navigate("/crystallization");
                  }}
                >
                  All 7 pairs →
                </a>
              </div>
              <div className="panel-body">
                {entry.gap && twinBase && twinInst ? (
                  <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
                    <div className="mono" style={{ fontSize: 12, color: "var(--ink-3)" }}>
                      Family: <strong>{entry.gap.model_family}</strong> · Gap =
                      ERR(Base) − ERR(Instruct)
                    </div>
                    <div style={{ fontSize: 28, fontWeight: 800 }} className="mono tnum">
                      {fmtSigned(entry.gap.crystallization_gap * 100, 1)}%
                    </div>
                    <div style={{ display: "flex", flexDirection: "column", gap: 6, fontSize: 13 }} className="tnum">
                      <div>
                        Base:{" "}
                        <a
                          href={`/models/${modelToSlug(twinBase.record.model)}`}
                          onClick={(e) => {
                            e.preventDefault();
                            navigate(`/models/${modelToSlug(twinBase.record.model)}`);
                          }}
                        >
                          {shortModelName(twinBase.record.model)}
                        </a>{" "}
                        — ERR <strong>{fmtPct(entry.gap.base_err, 1)}</strong>
                      </div>
                      <div>
                        Instruct:{" "}
                        <a
                          href={`/models/${modelToSlug(twinInst.record.model)}`}
                          onClick={(e) => {
                            e.preventDefault();
                            navigate(`/models/${modelToSlug(twinInst.record.model)}`);
                          }}
                        >
                          {shortModelName(twinInst.record.model)}
                        </a>{" "}
                        — ERR <strong>{fmtPct(entry.gap.instruct_err, 1)}</strong>
                      </div>
                    </div>
                  </div>
                ) : (
                  <div style={{ color: "var(--ink-3)", fontSize: 13 }}>
                    No matched Base/Instruct Crystallization Gap pair registered
                    for this checkpoint.
                  </div>
                )}
              </div>
            </div>
          </section>

          <section className="panel" style={{ marginBottom: 16 }}>
            <div className="panel-head">
              <h2 className="panel-title">All Recorded Tracks ({entry.runs.length})</h2>
            </div>
            <div className="table-scroll">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Run ID</th>
                    <th>Task</th>
                    <th>Track · Regime</th>
                    <th className="num-col">Base → Cand</th>
                    <th className="num-col">Gain</th>
                    <th className="num-col">TV / KL</th>
                    <th className="num-col">Δ/TV</th>
                    <th>Verdict</th>
                  </tr>
                </thead>
                <tbody>
                  {entry.runs.map((run) => (
                    <tr
                      key={run.id}
                      style={{
                        background:
                          run.id === activeRun.id
                            ? "var(--accent-soft)"
                            : undefined,
                        cursor: "pointer",
                      }}
                      onClick={() => setSelectedRunId(run.id)}
                    >
                      <td className="mono" style={{ fontSize: 11.5 }}>
                        {run.id}
                      </td>
                      <td className="mono">{run.record.task}</td>
                      <td>
                        <span className="badge">{run.record.track ?? "—"}</span>{" "}
                        <span className="badge">{run.record.regime ?? "rlvr"}</span>
                      </td>
                      <td className="num-col">
                        {fmtPct(run.record.base_accuracy, 1)} →{" "}
                        {fmtPct(run.record.cand_accuracy, 1)}
                      </td>
                      <td
                        className={`num-col ${
                          run.record.delta_pts > 0
                            ? "pos"
                            : run.record.delta_pts < 0
                              ? "neg"
                              : ""
                        }`}
                      >
                        {fmtSigned(run.record.delta_pts)}
                      </td>
                      <td className="num-col">
                        {fmtNum(run.record.tv_vs_base, 4)} /{" "}
                        {fmtNum(run.record.kl_vs_base, 4)}
                      </td>
                      <td className="num-col">
                        {fmtNum(run.record.malleability_per_tv, 1)}
                      </td>
                      <td>
                        <VerdictBadge record={run.record} />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>

          <section className="panel">
            <div className="panel-head">
              <div>
                <h2 className="panel-title">Raw trialproof-run-v1 JSON</h2>
                <div className="panel-sub mono">
                  BLAKE3: {activeRun.digest_blake3}
                </div>
              </div>
              <div style={{ display: "flex", gap: 8 }}>
                <button
                  type="button"
                  className="btn btn-sm"
                  onClick={() => setShowRawJson((s) => !s)}
                >
                  {showRawJson ? "Collapse JSON" : "Expand JSON"}
                </button>
                <button
                  type="button"
                  className="btn btn-sm btn-primary"
                  onClick={handleDownloadJson}
                >
                  Download .json
                </button>
              </div>
            </div>
            {showRawJson && (
              <div className="panel-body">
                <pre className="code-block">
                  {JSON.stringify(activeRun.record, null, 2)}
                </pre>
              </div>
            )}
          </section>
        </>
      )}
    </div>
  );
}
