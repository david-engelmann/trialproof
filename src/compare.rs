//! Pairwise comparison, Pareto frontier, and Crystallization Gap analysis.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::schema::{CrystallizationGap, EnrichedRecord};

/// Pairwise delta comparison between two enriched `trialproof-run-v1` records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TwinComparison {
    pub a_id: String,
    pub b_id: String,
    pub a_model: String,
    pub b_model: String,
    pub delta_pts_diff: f64,
    pub cand_accuracy_diff_pts: f64,
    pub err_diff: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub malleability_diff: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tv_diff: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cand_tps_ratio: Option<f64>,
    /// `ERR(a) - ERR(b)`. Meaningful as Crystallization Gap when `a` is base and `b` is instruct.
    pub crystallization_gap: f64,
}

/// Compare two enriched records (`a` minus `b`).
pub fn compare_twins(a: &EnrichedRecord, b: &EnrichedRecord) -> TwinComparison {
    let malleability_diff = match (a.record.malleability_per_tv, b.record.malleability_per_tv) {
        (Some(ma), Some(mb)) => Some(round4(ma - mb)),
        _ => None,
    };
    let tv_diff = match (a.record.tv_vs_base, b.record.tv_vs_base) {
        (Some(ta), Some(tb)) => Some(round6(ta - tb)),
        _ => None,
    };
    let cand_tps_ratio = match (a.record.cand_tokens_per_s, b.record.cand_tokens_per_s) {
        (Some(ta), Some(tb)) if tb > 0.0 => Some(round4(ta / tb)),
        _ => None,
    };
    let err_diff = round6(a.record.error_reduction_ratio - b.record.error_reduction_ratio);
    TwinComparison {
        a_id: a.id.clone(),
        b_id: b.id.clone(),
        a_model: a.record.model.clone(),
        b_model: b.record.model.clone(),
        delta_pts_diff: round4(a.record.delta_pts - b.record.delta_pts),
        cand_accuracy_diff_pts: round4((a.record.cand_accuracy - b.record.cand_accuracy) * 100.0),
        err_diff,
        malleability_diff,
        tv_diff,
        cand_tps_ratio,
        crystallization_gap: err_diff,
    }
}

/// Compute the Pareto frontier maximizing `delta_pts` and minimizing `tv_vs_base`.
///
/// Only records with measured finite `tv_vs_base` participate. Returns record IDs
/// ordered by ascending `tv_vs_base`.
pub fn compute_pareto_frontier(records: &[EnrichedRecord]) -> Vec<String> {
    let mut candidates: Vec<&EnrichedRecord> = records
        .iter()
        .filter(|r| matches!(r.record.tv_vs_base, Some(tv) if tv.is_finite() && tv >= 0.0))
        .collect();

    candidates.sort_by(|a, b| {
        let ta = a.record.tv_vs_base.unwrap_or(f64::INFINITY);
        let tb = b.record.tv_vs_base.unwrap_or(f64::INFINITY);
        ta.total_cmp(&tb)
            .then_with(|| b.record.delta_pts.total_cmp(&a.record.delta_pts))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut frontier = Vec::new();
    let mut best_gain = f64::NEG_INFINITY;
    for rec in candidates {
        let gain = rec.record.delta_pts;
        if gain > best_gain + 1e-9 {
            frontier.push(rec.id.clone());
            best_gain = gain;
        }
    }
    frontier
}

fn infer_variant_and_family(rec: &EnrichedRecord) -> (String, String) {
    let model = rec.record.model.trim();
    let lower = model.to_ascii_lowercase();
    let explicit = rec
        .record
        .model_variant
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase());

    let variant = if let Some(v) = explicit {
        v
    } else if lower.ends_with("-instruct") || lower.ends_with("-it") || lower.ends_with("-chat") {
        "instruct".to_string()
    } else {
        "base".to_string()
    };

    let mut family = lower;
    for suffix in ["-instruct", "-it", "-chat", "-base"] {
        if let Some(stripped) = family.strip_suffix(suffix) {
            family = stripped.to_string();
            break;
        }
    }
    (family, variant)
}

type VariantBucket<'a> = (Vec<&'a EnrichedRecord>, Vec<&'a EnrichedRecord>);
type FamilyTaskKey = (String, String, String);

/// Pair same-family `base` vs `instruct` runs on the same `(task, split)` and
/// compute `crystallization_gap = ERR(base) - ERR(instruct)`.
pub fn compute_crystallization_gaps(records: &[EnrichedRecord]) -> Vec<CrystallizationGap> {
    let mut groups: BTreeMap<FamilyTaskKey, VariantBucket<'_>> = BTreeMap::new();

    for rec in records {
        let (family, variant) = infer_variant_and_family(rec);
        let entry = groups
            .entry((family, rec.record.task.clone(), rec.record.split.clone()))
            .or_default();
        if variant == "instruct" {
            entry.1.push(rec);
        } else if variant == "base" {
            entry.0.push(rec);
        }
    }

    let mut gaps = Vec::new();
    for ((family, task, split), (bases, instructs)) in groups {
        if bases.is_empty() || instructs.is_empty() {
            continue;
        }
        let best_base = bases
            .iter()
            .max_by(|a, b| {
                a.record
                    .error_reduction_ratio
                    .total_cmp(&b.record.error_reduction_ratio)
            })
            .copied()
            .expect("non-empty");
        let best_inst = instructs
            .iter()
            .max_by(|a, b| {
                a.record
                    .error_reduction_ratio
                    .total_cmp(&b.record.error_reduction_ratio)
            })
            .copied()
            .expect("non-empty");
        gaps.push(CrystallizationGap {
            model_family: family,
            task,
            split,
            base_run_id: best_base.id.clone(),
            instruct_run_id: best_inst.id.clone(),
            base_err: round6(best_base.record.error_reduction_ratio),
            instruct_err: round6(best_inst.record.error_reduction_ratio),
            crystallization_gap: round6(
                best_base.record.error_reduction_ratio - best_inst.record.error_reduction_ratio,
            ),
        });
    }
    gaps
}

fn round4(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

fn round6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}
