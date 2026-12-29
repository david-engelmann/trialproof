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
/// Only strictly positive-gain records with measured finite `tv_vs_base` participate.
/// Returns record IDs ordered by ascending `tv_vs_base`.
pub fn compute_pareto_frontier(records: &[EnrichedRecord]) -> Vec<String> {
    let mut candidates: Vec<&EnrichedRecord> = records
        .iter()
        .filter(|r| {
            r.record.delta_pts > 0.0
                && matches!(r.record.tv_vs_base, Some(tv) if tv.is_finite() && tv >= 0.0)
        })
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
    } else if lower.ends_with("-instruct")
        || lower.ends_with("-it")
        || lower.ends_with("-chat")
        || lower.contains("-instruct-")
        || lower.contains("-it-")
        || lower.contains("-chat-")
    {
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
    for infix in ["-instruct-", "-it-", "-chat-", "-base-"] {
        if family.contains(infix) {
            family = family.replace(infix, "-");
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TRIALPROOF_SCHEMA;
    use crate::schema::TrialproofRecord;
    use crate::stats::{compute_axes, enrich_record};

    fn make_record(
        model: &str,
        variant: Option<&str>,
        base_acc: f64,
        cand_acc: f64,
    ) -> EnrichedRecord {
        let (delta_pts, err, mal, pinsker) = compute_axes(base_acc, cand_acc, None, None);
        let rec = TrialproofRecord {
            schema: TRIALPROOF_SCHEMA.to_string(),
            suite: "suite-v1".to_string(),
            model: model.to_string(),
            task: "tpl1_novel_dsl".to_string(),
            split: "test".to_string(),
            n: 500,
            manifest_sha256: None,
            base_accuracy: base_acc,
            cand_accuracy: cand_acc,
            delta_pts,
            error_reduction_ratio: err,
            tv_vs_base: None,
            kl_vs_base: None,
            malleability_per_tv: mal,
            pinsker_looseness_x: pinsker,
            base_tokens_per_s: None,
            cand_tokens_per_s: None,
            repair_turns: 0,
            vote_n: 1,
            paired_stats: None,
            reference_model: None,
            retention: None,
            receipt: None,
            run_id: Some(model.to_string()),
            framework: Some("durer".to_string()),
            model_variant: variant.map(str::to_string),
            params_b: None,
            license: None,
            provenance_url: None,
            attestation_digest_blake3: None,
            notes: None,
            region: None,
            lab: None,
            tier_class: None,
            regime: None,
            track: None,
            pre_rl_headroom: None,
            lr_bandwidth: None,
            compounding_curve: None,
            schlieren_diff: None,
            quantization_fidelity: None,
            quant_format: None,
            grader_version: None,
        };
        enrich_record(rec, Some(model.to_string()))
    }

    #[test]
    fn pairs_apertus_infix_and_inkling_suffix_variants() {
        let records = vec![
            make_record("swiss-ai/Apertus-8B-2509", None, 0.1, 0.55),
            make_record("swiss-ai/Apertus-8B-Instruct-2509", None, 0.2, 0.4),
            make_record(
                "thinkingmachines/Inkling-2-Mini-Base",
                Some("base"),
                0.0,
                0.6,
            ),
            make_record(
                "thinkingmachines/Inkling-2-Mini",
                Some("instruct"),
                0.2,
                0.9,
            ),
        ];

        let gaps = compute_crystallization_gaps(&records);
        assert_eq!(gaps.len(), 2, "got gaps: {gaps:?}");

        let apertus = gaps
            .iter()
            .find(|g| g.model_family == "swiss-ai/apertus-8b-2509")
            .expect("apertus pair");
        assert!((apertus.base_err - 0.5).abs() < 1e-6);
        assert!((apertus.instruct_err - 0.25).abs() < 1e-6);
        assert!((apertus.crystallization_gap - 0.25).abs() < 1e-6);

        let inkling = gaps
            .iter()
            .find(|g| g.model_family == "thinkingmachines/inkling-2-mini")
            .expect("inkling pair");
        assert!((inkling.base_err - 0.6).abs() < 1e-6);
        assert!((inkling.instruct_err - 0.875).abs() < 1e-6);
        assert!((inkling.crystallization_gap - (-0.275)).abs() < 1e-6);
    }

    #[test]
    fn pareto_frontier_excludes_non_positive_gain_low_tv_runs() {
        let mut flat = make_record(
            "thinkingmachines/Inkling-2-Mini-Base",
            Some("base"),
            0.0,
            0.0,
        );
        flat.record.tv_vs_base = Some(0.0206);
        let mut neg = make_record("mistralai/Ministral-3-3B-Instruct-2512", None, 0.24, 0.04);
        neg.record.tv_vs_base = Some(0.01);
        let mut pos_low = make_record("microsoft/Phi-4-mini-instruct", None, 0.04, 0.52);
        pos_low.record.tv_vs_base = Some(0.055);
        let mut pos_high = make_record("Qwen/Qwen3.5-4B-Base", Some("base"), 0.0, 1.0);
        pos_high.record.tv_vs_base = Some(0.082);

        let frontier = compute_pareto_frontier(&[flat, neg, pos_low.clone(), pos_high.clone()]);
        assert_eq!(frontier, vec![pos_low.id, pos_high.id]);
    }
}
