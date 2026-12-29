import { useMemo, useState } from "react";
import { GradeBadge, QuantBadge, RegionBadge, VerdictBadge } from "../components/VerdictBadge";
import {
  fmtNum,
  fmtPct,
  fmtSigned,
  modelToSlug,
  RECORDS,
  resolveQuantFormat,
  shortModelName,
  SUITE_MODELS,
} from "../lib/data";
import {
  getGateVerdict,
  recommendModels,
  type PickerGoal,
} from "../lib/picker";

interface LeaderboardPageProps {
  navigate: (to: string) => void;
}

type SortKey =
  | "malleability"
  | "gain"
  | "err"
  | "tv"
  | "kl"
  | "speed"
  | "n";

export function LeaderboardPage({ navigate }: LeaderboardPageProps) {
  // Picker state
  const [maxVram, setMaxVram] = useState<number>(24);
  const [pickerRegion, setPickerRegion] = useState<string>("ALL");
  const [pickerLicense, setPickerLicense] = useState<string>("ALL");
  const [pickerGoal, setPickerGoal] = useState<PickerGoal>("malleability");

  // Table state
  const [trackFilter, setTrackFilter] = useState<string>("ALL");
  const [regionFilter, setRegionFilter] = useState<string>("ALL");
  const [quantFilter, setQuantFilter] = useState<string>("ALL");
  const [verdictFilter, setVerdictFilter] = useState<string>("ALL");
  const [search, setSearch] = useState<string>("");
  const [sortKey, setSortKey] = useState<SortKey>("malleability");
  const [sortAsc, setSortAsc] = useState<boolean>(false);

  const recommendations = useMemo(
    () =>
      recommendModels(RECORDS, SUITE_MODELS, {
        maxVramGb: maxVram,
        region: pickerRegion,
        license: pickerLicense,
        goal: pickerGoal,
      }),
    [maxVram, pickerRegion, pickerLicense, pickerGoal]
  );

  const filteredRows = useMemo(() => {
    const q = search.trim().toLowerCase();
    const list = RECORDS.filter((er) => {
      const r = er.record;
      if (trackFilter !== "ALL" && r.track !== trackFilter) return false;
      if (regionFilter !== "ALL" && (r.region ?? "") !== regionFilter) return false;
      if (quantFilter !== "ALL") {
        const qf = resolveQuantFormat(r.model, r.quant_format).toLowerCase();
        if (qf !== quantFilter.toLowerCase()) return false;
      }
      if (verdictFilter !== "ALL") {
        const vk = getGateVerdict(r).kind;
        if (verdictFilter === "promoted" && vk !== "promoted") return false;
        if (verdictFilter === "veto" && vk !== "kl_veto" && vk !== "tv_veto" && vk !== "gate_veto")
          return false;
        if (verdictFilter === "rejected" && vk !== "rejected") return false;
      }
      if (q) {
        const hay = `${r.model} ${r.task} ${r.track ?? ""} ${r.region ?? ""} ${er.id}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    list.sort((a, b) => {
      const ra = a.record;
      const rb = b.record;
      let cmp = 0;
      switch (sortKey) {
        case "gain":
          cmp = rb.delta_pts - ra.delta_pts;
          break;
        case "err":
          cmp = rb.error_reduction_ratio - ra.error_reduction_ratio;
          break;
        case "tv":
          cmp = (ra.tv_vs_base ?? 9) - (rb.tv_vs_base ?? 9);
          break;
        case "kl":
          cmp = (ra.kl_vs_base ?? 99) - (rb.kl_vs_base ?? 99);
          break;
        case "speed":
          cmp = (rb.cand_tokens_per_s ?? -1) - (ra.cand_tokens_per_s ?? -1);
          break;
        case "n":
          cmp = rb.n - ra.n;
          break;
        case "malleability":
        default:
          cmp = (rb.malleability_per_tv ?? -1e9) - (ra.malleability_per_tv ?? -1e9);
          break;
      }
      return sortAsc ? -cmp : cmp;
    });
    return list;
  }, [trackFilter, regionFilter, quantFilter, verdictFilter, search, sortKey, sortAsc]);

  const toggleSort = (key: SortKey) => {
    if (sortKey === key) {
      setSortAsc((a) => !a);
    } else {
      setSortKey(key);
      setSortAsc(false);
    }
  };

  const sortArrow = (key: SortKey) =>
    sortKey === key ? (sortAsc ? " ↑" : " ↓") : "";

  return (
    <div>
      <section className="hero">
        <span className="eyebrow">Leaderboard &amp; Hardware Model Picker</span>
        <h1 className="page-title">Full Malleability Matrix</h1>
        <p className="page-lead">
          Filter and rank all <strong>{RECORDS.length}</strong> verified paired
          runs across tracks, regions, quantization formats, and gate verdicts.
          Every checkpoint links directly to its full metallurgical profile.
        </p>
      </section>

      <section className="panel" style={{ marginBottom: 24 }}>
        <div className="panel-head">
          <div>
            <h2 className="panel-title">Hardware &amp; Goal Model Picker</h2>
            <div className="panel-sub">
              Uses <code>suite-v1-launch.json</code> <code>min_vram_gb</code> ·
              Never recommends non-positive (<code>Δ ≤ 0</code>) runs · Prefers{" "}
              <code>promote: true</code>
            </div>
          </div>
          <span className="badge badge-promoted">
            {recommendations.length} positive candidates
          </span>
        </div>
        <div className="panel-body">
          <div style={{ display: "flex", flexWrap: "wrap", gap: 14, alignItems: "end" }}>
            <label style={{ display: "flex", flexDirection: "column", gap: 4, fontSize: 12 }}>
              <span className="mono" style={{ color: "var(--ink-3)", fontWeight: 700 }}>
                GPU VRAM CAP
              </span>
              <select
                className="select"
                value={maxVram}
                onChange={(e) => setMaxVram(Number(e.target.value))}
              >
                {[8, 16, 24, 40, 80].map((v) => (
                  <option key={v} value={v}>
                    ≤ {v} GB VRAM
                  </option>
                ))}
              </select>
            </label>

            <label style={{ display: "flex", flexDirection: "column", gap: 4, fontSize: 12 }}>
              <span className="mono" style={{ color: "var(--ink-3)", fontWeight: 700 }}>
                REGION
              </span>
              <select
                className="select"
                value={pickerRegion}
                onChange={(e) => setPickerRegion(e.target.value)}
              >
                <option value="ALL">All Regions</option>
                <option value="CN">CN</option>
                <option value="US">US</option>
                <option value="EU">EU</option>
              </select>
            </label>

            <label style={{ display: "flex", flexDirection: "column", gap: 4, fontSize: 12 }}>
              <span className="mono" style={{ color: "var(--ink-3)", fontWeight: 700 }}>
                LICENSE
              </span>
              <select
                className="select"
                value={pickerLicense}
                onChange={(e) => setPickerLicense(e.target.value)}
              >
                <option value="ALL">Apache-2.0 / MIT</option>
                <option value="Apache-2.0">Apache-2.0</option>
                <option value="MIT">MIT</option>
              </select>
            </label>

            <label style={{ display: "flex", flexDirection: "column", gap: 4, fontSize: 12 }}>
              <span className="mono" style={{ color: "var(--ink-3)", fontWeight: 700 }}>
                OPTIMIZE GOAL
              </span>
              <select
                className="select"
                value={pickerGoal}
                onChange={(e) => setPickerGoal(e.target.value as PickerGoal)}
              >
                <option value="malleability">Best Malleability (Δ/TV)</option>
                <option value="gain">Max Gain (pts)</option>
                <option value="err">Max ERR</option>
                <option value="low_drift">Lowest TV Drift</option>
                <option value="speed">Fastest Throughput (tok/s)</option>
              </select>
            </label>
          </div>

          {recommendations.length === 0 ? (
            <div className="callout warn" style={{ marginTop: 14 }}>
              No positive-gain (<code>Δ &gt; 0</code>) checkpoints match those
              constraints. Try raising GPU VRAM or broadening Region/License.
            </div>
          ) : (
            <div className="picker-grid">
              {recommendations.slice(0, 6).map((rec, i) => {
                const r = rec.entry.record;
                return (
                  <div
                    key={rec.entry.id}
                    className={`picker-card${rec.isPromoted ? " promoted" : ""}`}
                  >
                    <div
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        alignItems: "center",
                        gap: 6,
                      }}
                    >
                      <span className="mono" style={{ fontSize: 11, color: "var(--ink-3)" }}>
                        #{i + 1} · {rec.vramGb}GB VRAM
                      </span>
                      <VerdictBadge record={r} />
                    </div>
                    <a
                      href={`/models/${modelToSlug(r.model)}`}
                      style={{ fontWeight: 780, fontSize: 14.5 }}
                      onClick={(e) => {
                        e.preventDefault();
                        navigate(`/models/${modelToSlug(r.model)}`);
                      }}
                    >
                      {shortModelName(r.model)}
                    </a>
                    <div style={{ fontSize: 12, color: "var(--ink-2)" }} className="tnum">
                      {r.task} ({r.track ?? "—"}) ·{" "}
                      <strong className="pos">{fmtSigned(r.delta_pts)} pts</strong> ·{" "}
                      Δ/TV <strong>{fmtNum(r.malleability_per_tv, 1)}</strong>
                    </div>
                    <div style={{ display: "flex", flexWrap: "wrap", gap: 5, marginTop: "auto" }}>
                      <RegionBadge region={r.region} />
                      <QuantBadge quant={resolveQuantFormat(r.model, r.quant_format)} />
                      <span className="badge">{r.license ?? rec.spec?.license ?? "—"}</span>
                      <GradeBadge grade={rec.entry.malleability_grade} />
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </section>

      <div className="filter-bar">
        <input
          type="search"
          className="input"
          placeholder="Search model, task, run ID…"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ minWidth: 210 }}
        />
        <select
          className="select"
          value={trackFilter}
          onChange={(e) => setTrackFilter(e.target.value)}
          aria-label="Filter by track"
        >
          <option value="ALL">All Tracks</option>
          <option value="standard-v1">standard-v1</option>
          <option value="open-v1">open-v1</option>
        </select>
        <select
          className="select"
          value={regionFilter}
          onChange={(e) => setRegionFilter(e.target.value)}
          aria-label="Filter by region"
        >
          <option value="ALL">All Regions</option>
          <option value="CN">CN</option>
          <option value="US">US</option>
          <option value="EU">EU</option>
        </select>
        <select
          className="select"
          value={quantFilter}
          onChange={(e) => setQuantFilter(e.target.value)}
          aria-label="Filter by quant format"
        >
          <option value="ALL">All Quant</option>
          <option value="bf16">bf16</option>
          <option value="mxfp4">mxfp4</option>
          <option value="modelopt">modelopt</option>
        </select>
        <select
          className="select"
          value={verdictFilter}
          onChange={(e) => setVerdictFilter(e.target.value)}
          aria-label="Filter by verdict"
        >
          <option value="ALL">All Verdicts</option>
          <option value="promoted">Promoted</option>
          <option value="veto">KL / TV Veto</option>
          <option value="rejected">Rejected</option>
        </select>
        <span
          className="mono tnum"
          style={{ marginLeft: "auto", fontSize: 12, color: "var(--ink-3)" }}
        >
          {filteredRows.length} rows
        </span>
      </div>

      <section className="panel">
        <div className="table-scroll">
          <table className="data-table">
            <thead>
              <tr>
                <th>Model</th>
                <th>Reg / Q</th>
                <th>Task · Track</th>
                <th className="num-col sortable" onClick={() => toggleSort("n")}>
                  n{sortArrow("n")}
                </th>
                <th className="num-col">Base → Cand</th>
                <th className="num-col sortable" onClick={() => toggleSort("gain")}>
                  Gain{sortArrow("gain")}
                </th>
                <th className="num-col sortable" onClick={() => toggleSort("err")}>
                  ERR{sortArrow("err")}
                </th>
                <th className="num-col sortable" onClick={() => toggleSort("tv")}>
                  TV{sortArrow("tv")}
                </th>
                <th className="num-col sortable" onClick={() => toggleSort("kl")}>
                  KL{sortArrow("kl")}
                </th>
                <th
                  className="num-col sortable"
                  onClick={() => toggleSort("malleability")}
                >
                  Δ/TV{sortArrow("malleability")}
                </th>
                <th className="num-col sortable" onClick={() => toggleSort("speed")}>
                  tok/s{sortArrow("speed")}
                </th>
                <th>Verdict</th>
                <th>Grade</th>
              </tr>
            </thead>
            <tbody>
              {filteredRows.map((er) => {
                const r = er.record;
                const slug = modelToSlug(r.model);
                const q = resolveQuantFormat(r.model, r.quant_format);
                return (
                  <tr
                    key={er.id}
                    className="clickable-row"
                    onClick={() => navigate(`/models/${slug}`)}
                  >
                    <td>
                      <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <a
                          href={`/models/${slug}`}
                          style={{ fontWeight: 700 }}
                          onClick={(e) => {
                            e.preventDefault();
                            e.stopPropagation();
                            navigate(`/models/${slug}`);
                          }}
                        >
                          {shortModelName(r.model)}
                        </a>
                        {er.on_pareto_frontier && r.paired_stats?.promote === true && (
                          <span className="badge badge-pareto" title="Certified Pareto Champion">
                            ★
                          </span>
                        )}
                      </div>
                      <div
                        className="mono"
                        style={{ fontSize: 10.5, color: "var(--ink-3)" }}
                      >
                        {er.id}
                      </div>
                    </td>
                    <td>
                      <div style={{ display: "flex", gap: 4, flexWrap: "wrap" }}>
                        <RegionBadge region={r.region} />
                        <QuantBadge quant={q} />
                      </div>
                    </td>
                    <td>
                      <div className="mono" style={{ fontSize: 12 }}>
                        {r.task}
                      </div>
                      <div style={{ fontSize: 11, color: "var(--ink-3)" }}>
                        {r.track ?? "—"} · {r.regime ?? "rlvr"}
                      </div>
                    </td>
                    <td className="num-col">{r.n}</td>
                    <td className="num-col">
                      {fmtPct(r.base_accuracy, 1)} → {fmtPct(r.cand_accuracy, 1)}
                    </td>
                    <td
                      className={`num-col ${
                        r.delta_pts > 0 ? "pos" : r.delta_pts < 0 ? "neg" : ""
                      }`}
                    >
                      {fmtSigned(r.delta_pts)}
                    </td>
                    <td className="num-col">
                      {fmtPct(r.error_reduction_ratio, 1)}
                    </td>
                    <td
                      className={`num-col ${
                        r.tv_vs_base != null && r.tv_vs_base > 0.068 ? "neg" : ""
                      }`}
                    >
                      {fmtNum(r.tv_vs_base, 4)}
                    </td>
                    <td
                      className={`num-col ${
                        r.kl_vs_base != null && r.kl_vs_base > 0.430336
                          ? "warn-text"
                          : ""
                      }`}
                    >
                      {fmtNum(r.kl_vs_base, 4)}
                    </td>
                    <td className="num-col">
                      <strong>{fmtNum(r.malleability_per_tv, 1)}</strong>
                    </td>
                    <td className="num-col">
                      {fmtNum(r.cand_tokens_per_s, 1)}
                    </td>
                    <td>
                      <VerdictBadge record={r} />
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
      </section>
    </div>
  );
}
