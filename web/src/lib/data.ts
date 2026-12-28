import generated from "../data/generated.json";
import type {
  CrystallizationGap,
  EnrichedRecord,
  GeneratedBundle,
  SuiteModelSpec,
} from "./types";

const bundle = generated as unknown as GeneratedBundle;

export const INDEX = bundle.index;
export const SUITE_SPEC = bundle.suiteSpec;
export const RECORDS = INDEX.records;
export const SUITE_MODELS = SUITE_SPEC.models;
export const LAUNCH_MATRIX = INDEX.launch_matrix;
export const CRYSTALLIZATION_GAPS = INDEX.crystallization_gaps;

export const SPEC_BY_MODEL = new Map<string, SuiteModelSpec>(
  SUITE_MODELS.map((m) => [m.model.toLowerCase(), m])
);

export const TIER3_CAVEAT_MODELS = new Set([
  "openai/gpt-oss-20b",
  "thinkingmachines/inkling-2-mini-base",
  "thinkingmachines/inkling-2-mini",
]);

export function hasTier3Caveat(model: string): boolean {
  return TIER3_CAVEAT_MODELS.has(model.toLowerCase());
}

/** Deterministic URL-safe slug for any checkpoint ID. */
export function modelToSlug(model: string): string {
  return model.toLowerCase().replace(/[^a-z0-9.]+/g, "-").replace(/^-|-$/g, "");
}

export function shortModelName(model: string): string {
  const idx = model.indexOf("/");
  return idx >= 0 ? model.slice(idx + 1) : model;
}

export interface ModelDirectoryEntry {
  slug: string;
  model: string;
  spec: SuiteModelSpec | null;
  runs: EnrichedRecord[];
  bestRun: EnrichedRecord | null;
  gap: CrystallizationGap | null;
  counterpartSlug: string | null;
  region: string;
  license: string;
  paramsB: number;
  vramGb: number;
  quantFormat: string;
}

export const MODEL_DIRECTORY: ModelDirectoryEntry[] = (() => {
  const byModel = new Map<string, { model: string; runs: EnrichedRecord[] }>();

  for (const spec of SUITE_MODELS) {
    byModel.set(spec.model.toLowerCase(), { model: spec.model, runs: [] });
  }
  for (const er of RECORDS) {
    const key = er.record.model.toLowerCase();
    const existing = byModel.get(key);
    if (existing) {
      existing.runs.push(er);
    } else {
      byModel.set(key, { model: er.record.model, runs: [er] });
    }
  }

  const gapByRunId = new Map<string, CrystallizationGap>();
  for (const g of CRYSTALLIZATION_GAPS) {
    gapByRunId.set(g.base_run_id, g);
    gapByRunId.set(g.instruct_run_id, g);
  }

  const entries: ModelDirectoryEntry[] = [];
  for (const { model, runs } of byModel.values()) {
    const spec = SPEC_BY_MODEL.get(model.toLowerCase()) ?? null;
    const sortedRuns = runs.slice().sort((a, b) => {
      const ma = a.record.malleability_per_tv ?? -1e9;
      const mb = b.record.malleability_per_tv ?? -1e9;
      return mb - ma;
    });
    let gap: CrystallizationGap | null = null;
    for (const r of sortedRuns) {
      const hit = gapByRunId.get(r.id);
      if (hit) {
        gap = hit;
        break;
      }
    }
    const counterpartModel = spec?.paired_counterpart ?? null;
    const quantFormat =
      spec?.quant_format ??
      sortedRuns[0]?.record.quant_format ??
      "bf16";
    entries.push({
      slug: modelToSlug(model),
      model,
      spec,
      runs: sortedRuns,
      bestRun: sortedRuns[0] ?? null,
      gap,
      counterpartSlug: counterpartModel ? modelToSlug(counterpartModel) : null,
      region: spec?.region ?? sortedRuns[0]?.record.region ?? "GLOBAL",
      license: spec?.license ?? sortedRuns[0]?.record.license ?? "Apache-2.0",
      paramsB: spec?.params_b ?? sortedRuns[0]?.record.params_b ?? 0,
      vramGb: spec?.min_vram_gb ?? 16,
      quantFormat,
    });
  }

  return entries.sort((a, b) => a.paramsB - b.paramsB || a.model.localeCompare(b.model));
})();

export const MODEL_BY_SLUG = new Map<string, ModelDirectoryEntry>(
  MODEL_DIRECTORY.map((m) => [m.slug, m])
);

export const RECORD_BY_ID = new Map<string, EnrichedRecord>(
  RECORDS.map((r) => [r.id, r])
);

export function resolveQuantFormat(model: string, explicit?: string | null): string {
  if (explicit) return explicit;
  return SPEC_BY_MODEL.get(model.toLowerCase())?.quant_format ?? "bf16";
}

export function fmtPct(frac: number | null | undefined, digits = 2): string {
  if (frac == null || !Number.isFinite(frac)) return "—";
  return `${(frac * 100).toFixed(digits)}%`;
}

export function fmtSigned(n: number | null | undefined, digits = 2): string {
  if (n == null || !Number.isFinite(n)) return "—";
  const sign = n > 0 ? "+" : "";
  return `${sign}${n.toFixed(digits)}`;
}

export function fmtNum(n: number | null | undefined, digits = 4): string {
  if (n == null || !Number.isFinite(n)) return "—";
  return n.toFixed(digits);
}

export function fmtPValue(p: number | null | undefined): string {
  if (p == null || !Number.isFinite(p)) return "—";
  if (p === 0) return "<1e-300";
  if (p < 1e-4) return p.toExponential(2);
  return p.toFixed(4);
}

export function fmtEValue(e: number | null | undefined): string {
  if (e == null || !Number.isFinite(e)) return "—";
  if (e >= 1e5) return e.toExponential(2);
  if (e >= 100) return e.toFixed(0);
  return e.toFixed(2);
}

export function fmtTierLabel(tierClass: string | null | undefined): string {
  switch (tierClass) {
    case "tier1_edge_1_4b":
      return "Tier 1 · Edge (0.6–4B)";
    case "tier2_workstation_7_9b":
      return "Tier 2 · Workstation (7–12B)";
    case "tier3_flagship_20_26b":
      return "Tier 3 · Flagship (20–26B)";
    default:
      return "Unclassified";
  }
}

export const PROMOTED_COUNT = RECORDS.filter(
  (er) => er.record.paired_stats?.promote === true
).length;

export const OPEN_V1_COUNT = RECORDS.filter(
  (er) => er.record.track === "open-v1"
).length;
