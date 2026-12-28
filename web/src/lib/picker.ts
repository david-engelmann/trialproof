import type { EnrichedRecord, SuiteModelSpec } from "./types.js";

export const KL_GATE_MAX = 0.430336;
export const TV_GATE_MAX = 0.068;

export type GateVerdictKind =
  | "promoted"
  | "kl_veto"
  | "tv_veto"
  | "rejected"
  | "gate_veto"
  | "unrecorded";

export interface GateVerdict {
  kind: GateVerdictKind;
  label: string;
  rank: number;
}

export function getGateVerdict(rec: EnrichedRecord["record"]): GateVerdict {
  const promote = rec.paired_stats?.promote;
  if (promote === true) {
    return { kind: "promoted", label: "Promoted", rank: 4 };
  }
  if (promote === null || promote === undefined) {
    return { kind: "unrecorded", label: "—", rank: 2 };
  }
  if (rec.delta_pts <= 0) {
    return { kind: "rejected", label: "Rejected", rank: 0 };
  }
  if (rec.tv_vs_base != null && rec.tv_vs_base > TV_GATE_MAX) {
    return { kind: "tv_veto", label: "TV Veto", rank: 1 };
  }
  if (rec.kl_vs_base != null && rec.kl_vs_base > KL_GATE_MAX) {
    return { kind: "kl_veto", label: "KL Veto", rank: 1 };
  }
  return { kind: "gate_veto", label: "Gate Veto", rank: 1 };
}

export type PickerGoal =
  | "malleability"
  | "gain"
  | "err"
  | "low_drift"
  | "speed";

export interface PickerFilters {
  maxVramGb: number;
  region: string; // "ALL" | "CN" | "US" | "EU"
  license: string; // "ALL" | "Apache-2.0" | "MIT"
  goal: PickerGoal;
  task?: string; // "ALL" | specific task
  promotedOnly?: boolean;
}

export interface PickerRecommendation {
  entry: EnrichedRecord;
  spec: SuiteModelSpec | null;
  vramGb: number;
  verdict: GateVerdict;
  isPromoted: boolean;
}

export function resolveModelVram(
  model: string,
  paramsB: number | null | undefined,
  specByModel: Map<string, SuiteModelSpec>
): number {
  const spec = specByModel.get(model.toLowerCase());
  if (spec) return spec.min_vram_gb;
  const p = paramsB ?? 1.7;
  if (p <= 1.8) return 8;
  if (p <= 4.5) return 16;
  if (p <= 9.5) return 24;
  return 40;
}

function goalScore(entry: EnrichedRecord, goal: PickerGoal): number {
  const r = entry.record;
  switch (goal) {
    case "gain":
      return r.delta_pts;
    case "err":
      return r.error_reduction_ratio;
    case "low_drift":
      return r.tv_vs_base != null ? -r.tv_vs_base : -1e9;
    case "speed":
      return r.cand_tokens_per_s ?? -1;
    case "malleability":
    default:
      return r.malleability_per_tv ?? -1e9;
  }
}

/**
 * Hardware & Goal Model Picker.
 *
 * Strictly excludes any non-positive run (delta_pts <= 0) and prioritizes
 * certified `promote === true` runs before unpromoted positive runs.
 */
export function recommendModels(
  records: EnrichedRecord[],
  suiteModels: SuiteModelSpec[],
  filters: PickerFilters
): PickerRecommendation[] {
  const specByModel = new Map<string, SuiteModelSpec>();
  for (const m of suiteModels) {
    specByModel.set(m.model.toLowerCase(), m);
  }

  const candidates: PickerRecommendation[] = [];

  for (const entry of records) {
    const r = entry.record;
    // Never recommend non-positive runs
    if (r.delta_pts <= 0) continue;

    const spec = specByModel.get(r.model.toLowerCase()) ?? null;
    const vramGb = resolveModelVram(r.model, r.params_b, specByModel);
    if (vramGb > filters.maxVramGb) continue;

    const region = r.region ?? spec?.region ?? "";
    if (filters.region !== "ALL" && region !== filters.region) continue;

    const license = r.license ?? spec?.license ?? "";
    if (filters.license !== "ALL" && license !== filters.license) continue;

    if (filters.task && filters.task !== "ALL" && r.task !== filters.task) continue;

    const verdict = getGateVerdict(r);
    const isPromoted = verdict.kind === "promoted";
    if (filters.promotedOnly && !isPromoted) continue;

    candidates.push({ entry, spec, vramGb, verdict, isPromoted });
  }

  // Sort: promoted first, then goal metric descending
  candidates.sort((a, b) => {
    if (a.isPromoted !== b.isPromoted) {
      return a.isPromoted ? -1 : 1;
    }
    return goalScore(b.entry, filters.goal) - goalScore(a.entry, filters.goal);
  });

  // Deduplicate by model keeping the highest-ranked run per checkpoint
  const seen = new Set<string>();
  const deduped: PickerRecommendation[] = [];
  for (const c of candidates) {
    const key = c.entry.record.model.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    deduped.push(c);
  }

  return deduped;
}
