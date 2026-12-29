//! Wire-compatible `trialproof-run-v1` schema and enriched leaderboard types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::TRIALPROOF_INDEX_SCHEMA;

/// Pre-RL latent headroom diagnostics (e.g., `pass@8 - pass@1` and token entropy).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreRlHeadroom {
    pub pass_at_1: f64,
    pub pass_at_k: f64,
    pub k: usize,
    pub headroom_gap_pts: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mean_token_entropy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<usize>,
}

/// Learning-rate bandwidth sweep summary measuring practical tuning forgiveness.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LrBandwidth {
    pub lrs_tested: Vec<f64>,
    pub lrs_improved: usize,
    pub lrs_diverged: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_lr: Option<f64>,
    pub survival_rate: f64,
}

/// Single round point along a multi-round compounding trajectory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompoundingRound {
    pub round: usize,
    pub cand_accuracy: f64,
    pub delta_pts: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tv_vs_base: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kl_vs_base: Option<f64>,
    #[serde(default)]
    pub promoted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mean_abs_cosine_interference: Option<f64>,
}

/// White-box weight-diff metrics exported from `schlieren`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchlierenDiff {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stable_rank: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intruder_dims: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_singular_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_card_url: Option<String>,
}

/// Post-training quantization survival measurements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuantizationFidelity {
    pub quant_format: String,
    pub quant_accuracy: f64,
    pub retention_frac: f64,
}

/// Canonical `trialproof-run-v1` record matching `durer trialproof-export`
/// and external RL frameworks (`verl`, `SkyRL`, `TRL`, `OpenRLHF`, `Tinker`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrialproofRecord {
    pub schema: String,
    pub suite: String,
    pub model: String,
    pub task: String,
    pub split: String,
    pub n: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_sha256: Option<String>,
    pub base_accuracy: f64,
    pub cand_accuracy: f64,
    pub delta_pts: f64,
    pub error_reduction_ratio: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tv_vs_base: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kl_vs_base: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub malleability_per_tv: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinsker_looseness_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_tokens_per_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cand_tokens_per_s: Option<f64>,
    #[serde(default)]
    pub repair_turns: usize,
    #[serde(default = "default_vote_n")]
    pub vote_n: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_stats: Option<PairedStats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_model: Option<ReferenceModel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention: Option<BTreeMap<String, RetentionEntry>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<ReceiptRef>,

    // Optional vendor-neutral metadata fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framework: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_variant: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params_b: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attestation_digest_blake3: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,

    // Launch v1.0 malleability & regional roster fields (all optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lab: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_rl_headroom: Option<PreRlHeadroom>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lr_bandwidth: Option<LrBandwidth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compounding_curve: Option<Vec<CompoundingRound>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schlieren_diff: Option<SchlierenDiff>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantization_fidelity: Option<QuantizationFidelity>,
    /// Checkpoint weight precision / quantization format (e.g. `bf16`, `modelopt`, `mxfp4`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quant_format: Option<String>,
    /// Version identifier of the grader / harness that produced the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grader_version: Option<String>,
}

fn default_vote_n() -> usize {
    1
}

/// Paired discordant statistics between base and post-RL twin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairedStats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcnemar_p: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub e_value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discordant_gain: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discordant_loss: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promote: Option<bool>,
}

/// Reference larger untrained checkpoint for effective size multiplier comparison.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferenceModel {
    pub model: String,
    pub accuracy: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_per_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap_closed_frac: Option<f64>,
}

/// Retention elasticity result on an unrelated held-out capability task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetentionEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_accuracy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cand_accuracy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta_pts: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wins: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub losses: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<bool>,
}

/// Optional cryptographic receipt pointer (for example Ring-0 Ed25519 + RFC-6962 Merkle).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReceiptRef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub committed_version: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_digest_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merkle_root_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf_index: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring0_pubkey_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring0_signature_hex: Option<String>,
}

/// Verification tier assigned deterministically from record provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceTier {
    /// Sealed `test` split with manifest hash, paired stats, and cryptographic receipt.
    VerifiedReceipt,
    /// Sealed `test` split with manifest hash and paired discordant statistics.
    SealedPaired,
    /// Non-sealed (`dev` / `val`) or screening run without complete test attestation.
    DevScreening,
}

impl EvidenceTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VerifiedReceipt => "verified_receipt",
            Self::SealedPaired => "sealed_paired",
            Self::DevScreening => "dev_screening",
        }
    }

    pub fn display_label(self) -> &'static str {
        match self {
            Self::VerifiedReceipt => "Verified Receipt",
            Self::SealedPaired => "Sealed Paired",
            Self::DevScreening => "Dev Screening",
        }
    }
}

/// Enriched record containing computed 95% Wilson CIs, exact recomputed stats,
/// retention elasticity, transparent grade, canonical BLAKE3 digest, and evidence tier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnrichedRecord {
    pub id: String,
    pub digest_blake3: String,
    pub tier: EvidenceTier,
    pub base_ci95: [f64; 2],
    pub cand_ci95: [f64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recomputed_z: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recomputed_mcnemar_p: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recomputed_e_value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub throughput_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_retention_delta_pts: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention_elasticity: Option<f64>,
    pub malleability_grade: String,
    #[serde(default)]
    pub on_pareto_frontier: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_file: Option<String>,
    pub record: TrialproofRecord,
}

/// Pairwise Crystallization Gap comparing Base vs Instruct checkpoints of the same family.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrystallizationGap {
    pub model_family: String,
    pub task: String,
    pub split: String,
    pub base_run_id: String,
    pub instruct_run_id: String,
    pub base_err: f64,
    pub instruct_err: f64,
    /// `ERR(base) - ERR(instruct)`. Positive values indicate base retained more RL plasticity.
    pub crystallization_gap: f64,
}

/// Canonical two-tier launch matrix definition (`suites/suite-v1-launch.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaunchMatrix {
    pub schema: String,
    pub suite: String,
    pub description: String,
    pub models: Vec<LaunchModelSpec>,
    pub reference_ceilings: Vec<ReferenceCeilingSpec>,
    pub domains: Vec<DomainSpec>,
    pub retention_controls: Vec<RetentionControlSpec>,
}

/// Planned model entry in the CN / US / EU two-tier launch roster.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaunchModelSpec {
    pub model: String,
    pub family: String,
    pub region: String,
    pub lab: String,
    pub tier_class: String,
    pub params_b: f64,
    pub min_vram_gb: usize,
    pub license: String,
    pub variant: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_counterpart: Option<String>,
    /// Checkpoint weight precision / quantization format (e.g. `bf16`, `modelopt`, `mxfp4`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quant_format: Option<String>,
    #[serde(default)]
    pub notes: String,
}

/// Larger untrained reference ceiling checkpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferenceCeilingSpec {
    pub model: String,
    pub region: String,
    pub params_b: f64,
    pub license: String,
    pub target_tier: String,
}

/// Executable task domain in `suite-v1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DomainSpec {
    pub id: String,
    pub title: String,
    pub regimes: Vec<String>,
    pub verifier: String,
    pub zero_contamination: bool,
}

/// Fixed unrelated retention control task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetentionControlSpec {
    pub task: String,
    pub n: usize,
    pub max_drop_pts: f64,
}

/// Live coverage row pairing a launch model spec with ingested runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelCoverageRow {
    pub spec: LaunchModelSpec,
    pub status: String,
    pub run_count: usize,
    pub domains_covered: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_gain_pts: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_malleability: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_grade: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_tier: Option<EvidenceTier>,
}

/// Aggregated launch matrix status embedded inside `data.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuiteMatrixStatus {
    pub suite: String,
    pub total_models: usize,
    pub covered_models: usize,
    pub queued_models: usize,
    pub regions: BTreeMap<String, usize>,
    pub rows: Vec<ModelCoverageRow>,
    pub reference_ceilings: Vec<ReferenceCeilingSpec>,
    pub domains: Vec<DomainSpec>,
    pub retention_controls: Vec<RetentionControlSpec>,
}

/// Top-level JSON payload emitted as `docs/data.json` and embedded in `docs/index.html`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeaderboardIndex {
    pub schema: String,
    pub suite: String,
    pub record_count: usize,
    pub verified_receipt_count: usize,
    pub sealed_paired_count: usize,
    pub dev_screening_count: usize,
    pub pareto_frontier_ids: Vec<String>,
    pub crystallization_gaps: Vec<CrystallizationGap>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_matrix: Option<SuiteMatrixStatus>,
    pub records: Vec<EnrichedRecord>,
}

impl LeaderboardIndex {
    pub fn from_records(
        suite: impl Into<String>,
        mut records: Vec<EnrichedRecord>,
        pareto_frontier_ids: Vec<String>,
        crystallization_gaps: Vec<CrystallizationGap>,
        launch_matrix: Option<SuiteMatrixStatus>,
    ) -> Self {
        for rec in &mut records {
            rec.on_pareto_frontier = pareto_frontier_ids.iter().any(|id| id == &rec.id);
        }
        let verified_receipt_count = records
            .iter()
            .filter(|r| r.tier == EvidenceTier::VerifiedReceipt)
            .count();
        let sealed_paired_count = records
            .iter()
            .filter(|r| r.tier == EvidenceTier::SealedPaired)
            .count();
        let dev_screening_count = records
            .iter()
            .filter(|r| r.tier == EvidenceTier::DevScreening)
            .count();
        Self {
            schema: TRIALPROOF_INDEX_SCHEMA.to_string(),
            suite: suite.into(),
            record_count: records.len(),
            verified_receipt_count,
            sealed_paired_count,
            dev_screening_count,
            pareto_frontier_ids,
            crystallization_gaps,
            launch_matrix,
            records,
        }
    }
}
