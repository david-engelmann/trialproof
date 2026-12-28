//! Canonical two-tier CN / US / EU launch matrix loader and coverage tracker.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::TRIALPROOF_SUITE_SCHEMA;
use crate::schema::{EnrichedRecord, LaunchMatrix, ModelCoverageRow, SuiteMatrixStatus};

/// Load and validate a `trialproof-suite-v1` launch matrix JSON file.
pub fn load_launch_matrix(path: &Path) -> Result<LaunchMatrix, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let matrix: LaunchMatrix =
        serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))?;
    if matrix.schema != TRIALPROOF_SUITE_SCHEMA {
        return Err(format!(
            "launch matrix schema must be '{TRIALPROOF_SUITE_SCHEMA}', got '{}'",
            matrix.schema
        ));
    }
    if matrix.models.is_empty() {
        return Err("launch matrix must contain at least one model".to_string());
    }
    for spec in &matrix.models {
        if let Some(ref qfmt) = spec.quant_format
            && !crate::validate::is_valid_quant_format(qfmt)
        {
            return Err(format!(
                "launch matrix model '{}' has invalid quant_format='{qfmt}'",
                spec.model
            ));
        }
    }
    Ok(matrix)
}

/// Pair ingested `EnrichedRecord` runs against the locked launch matrix.
pub fn compute_matrix_status(
    matrix: &LaunchMatrix,
    records: &[EnrichedRecord],
) -> SuiteMatrixStatus {
    let mut regions: BTreeMap<String, usize> = BTreeMap::new();
    let mut rows = Vec::with_capacity(matrix.models.len());
    let mut covered_models = 0usize;

    for spec in &matrix.models {
        *regions.entry(spec.region.clone()).or_insert(0) += 1;
        let matched: Vec<&EnrichedRecord> = records
            .iter()
            .filter(|r| r.record.model.eq_ignore_ascii_case(&spec.model))
            .collect();

        if matched.is_empty() {
            rows.push(ModelCoverageRow {
                spec: spec.clone(),
                status: "queued".to_string(),
                run_count: 0,
                domains_covered: Vec::new(),
                best_gain_pts: None,
                best_malleability: None,
                best_grade: None,
                best_tier: None,
            });
            continue;
        }

        covered_models += 1;
        let mut domains: Vec<String> = matched.iter().map(|r| r.record.task.clone()).collect();
        domains.sort();
        domains.dedup();

        let best_gain_pts = matched
            .iter()
            .map(|r| r.record.delta_pts)
            .fold(f64::NEG_INFINITY, f64::max);
        let best_malleability = matched
            .iter()
            .filter_map(|r| r.record.malleability_per_tv)
            .reduce(f64::max);
        let best_tier = matched.iter().map(|r| r.tier).min();
        let best_grade = matched
            .iter()
            .min_by_key(|r| grade_rank(&r.malleability_grade))
            .map(|r| r.malleability_grade.clone());

        let status = match best_tier {
            Some(t) => t.as_str().to_string(),
            None => "dev_screening".to_string(),
        };

        rows.push(ModelCoverageRow {
            spec: spec.clone(),
            status,
            run_count: matched.len(),
            domains_covered: domains,
            best_gain_pts: Some(best_gain_pts),
            best_malleability,
            best_grade,
            best_tier,
        });
    }

    let total_models = matrix.models.len();
    SuiteMatrixStatus {
        suite: matrix.suite.clone(),
        total_models,
        covered_models,
        queued_models: total_models.saturating_sub(covered_models),
        regions,
        rows,
        reference_ceilings: matrix.reference_ceilings.clone(),
        domains: matrix.domains.clone(),
        retention_controls: matrix.retention_controls.clone(),
    }
}

fn grade_rank(g: &str) -> usize {
    match g {
        "A+" => 0,
        "A" => 1,
        "B" => 2,
        "C" => 3,
        "D" => 4,
        _ => 5,
    }
}
