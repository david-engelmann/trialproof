import { getGateVerdict } from "../lib/picker";
import type { EnrichedRecord } from "../lib/types";

export function VerdictBadge({ record }: { record: EnrichedRecord["record"] }) {
  const v = getGateVerdict(record);
  const cls =
    v.kind === "promoted"
      ? "badge badge-promoted"
      : v.kind === "kl_veto"
        ? "badge badge-kl"
        : v.kind === "tv_veto"
          ? "badge badge-tv"
          : v.kind === "rejected"
            ? "badge badge-rejected"
            : v.kind === "gate_veto"
              ? "badge badge-kl"
              : "badge";
  return <span className={cls}>{v.label}</span>;
}

export function GradeBadge({ grade }: { grade: string }) {
  const g = grade.toUpperCase();
  const cls =
    g === "A+"
      ? "badge badge-grade-ap"
      : g === "A"
        ? "badge badge-grade-a"
        : g === "B"
          ? "badge badge-grade-b"
          : "badge badge-grade-d";
  return <span className={cls}>{grade}</span>;
}

export function RegionBadge({ region }: { region?: string | null }) {
  if (!region) return null;
  return <span className="badge">{region}</span>;
}

export function QuantBadge({ quant }: { quant?: string | null }) {
  if (!quant) return null;
  return <span className="badge">{quant}</span>;
}
