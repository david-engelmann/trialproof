//! Fail-closed validation for `trialproof-run-v1` records.

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::TRIALPROOF_SCHEMA;
use crate::schema::{ReceiptRef, TrialproofRecord};
use crate::stats::{compute_axes, mcnemar_exact_p, paired_z};

/// Minimum paired evaluation sample size allowed in `trialproof`.
pub const MIN_SAMPLE_SIZE: usize = 30;

/// Maximum numerical discrepancy allowed for derived floating-point axes.
pub const AXIS_TOL: f64 = 1e-3;

/// Slack on Pinsker's inequality `TV <= sqrt(KL / 2)` for rounding in JSON exports.
pub const PINSKER_TOL: f64 = 1e-4;

/// Allowed regional labels.
pub const VALID_REGIONS: [&str; 4] = ["CN", "US", "EU", "GLOBAL"];
/// Allowed training regimes.
pub const VALID_REGIMES: [&str; 3] = ["rlvr", "sft", "hybrid"];
/// Allowed leaderboard tracks.
pub const VALID_TRACKS: [&str; 2] = ["standard-v1", "open-v1"];
/// Allowed parameter-size tier classes.
pub const VALID_TIER_CLASSES: [&str; 3] = [
    "tier1_edge_1_4b",
    "tier2_workstation_7_9b",
    "tier3_flagship_20_26b",
];

/// Validation result for a single `trialproof-run-v1` record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub strict: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationReport {
    fn from_lists(strict: bool, errors: Vec<String>, warnings: Vec<String>) -> Self {
        Self {
            valid: errors.is_empty(),
            strict,
            errors,
            warnings,
        }
    }
}

/// Returns `true` when `fmt` is a non-empty ASCII alphanumeric/`-`/`_` quantization identifier.
pub fn is_valid_quant_format(fmt: &str) -> bool {
    !fmt.is_empty()
        && fmt
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn check_hex(label: &str, value: &str, expected_bytes: usize, errors: &mut Vec<String>) {
    if value.len() != expected_bytes * 2 {
        errors.push(format!(
            "{label}: expected {} hex chars ({expected_bytes} bytes), got {}",
            expected_bytes * 2,
            value.len()
        ));
        return;
    }
    if hex::decode(value).is_err() {
        errors.push(format!("{label}: invalid hexadecimal encoding"));
    }
}

/// Cryptographically verify a `durer` Ring-0 Ed25519 receipt signature.
///
/// Exact canonical signed message:
/// `b"DURER-RECEIPT-V1\0" || committed_version.to_be_bytes() || artifact_digest_hex.as_bytes() || b"\0" || merkle_root_hex.as_bytes() || b"\0" || leaf_index.to_be_bytes()`
pub fn verify_receipt_signature(receipt: &ReceiptRef) -> Result<(), String> {
    let committed_version = receipt
        .committed_version
        .ok_or_else(|| "receipt.committed_version is required for signature verification".to_string())?;
    let digest_hex = receipt
        .artifact_digest_hex
        .as_deref()
        .ok_or_else(|| "receipt.artifact_digest_hex is required for signature verification".to_string())?;
    let root_hex = receipt
        .merkle_root_hex
        .as_deref()
        .ok_or_else(|| "receipt.merkle_root_hex is required for signature verification".to_string())?;
    let leaf_index = receipt
        .leaf_index
        .ok_or_else(|| "receipt.leaf_index is required for signature verification".to_string())?;
    let pk_hex = receipt
        .ring0_pubkey_hex
        .as_deref()
        .ok_or_else(|| "receipt.ring0_pubkey_hex is required for signature verification".to_string())?;
    let sig_hex = receipt
        .ring0_signature_hex
        .as_deref()
        .ok_or_else(|| "receipt.ring0_signature_hex is required for signature verification".to_string())?;

    if digest_hex.len() != 64 || hex::decode(digest_hex).is_err() {
        return Err("receipt.artifact_digest_hex must be 64 hex chars (32 bytes)".to_string());
    }
    if root_hex.len() != 64 || hex::decode(root_hex).is_err() {
        return Err("receipt.merkle_root_hex must be 64 hex chars (32 bytes)".to_string());
    }
    let pk_bytes = hex::decode(pk_hex)
        .map_err(|_| "receipt.ring0_pubkey_hex: invalid hexadecimal encoding".to_string())?;
    let pk_arr: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| "receipt.ring0_pubkey_hex: expected 64 hex chars (32 bytes)".to_string())?;
    let verifying_key = VerifyingKey::from_bytes(&pk_arr)
        .map_err(|_| "receipt.ring0_pubkey_hex: bytes are not a valid Ed25519 public key".to_string())?;

    let sig_bytes = hex::decode(sig_hex)
        .map_err(|_| "receipt.ring0_signature_hex: invalid hexadecimal encoding".to_string())?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "receipt.ring0_signature_hex: expected 128 hex chars (64 bytes)".to_string())?;
    let signature = Signature::from_bytes(&sig_arr);

    let mut msg = Vec::with_capacity(
        b"DURER-RECEIPT-V1\0".len() + 8 + digest_hex.len() + 1 + root_hex.len() + 1 + 8,
    );
    msg.extend_from_slice(b"DURER-RECEIPT-V1\0");
    msg.extend_from_slice(&committed_version.to_be_bytes());
    msg.extend_from_slice(digest_hex.as_bytes());
    msg.push(0);
    msg.extend_from_slice(root_hex.as_bytes());
    msg.push(0);
    msg.extend_from_slice(&leaf_index.to_be_bytes());

    verifying_key
        .verify_strict(&msg, &signature)
        .map_err(|e| format!("receipt Ed25519 signature verification failed: {e}"))
}

/// Validate a `TrialproofRecord` fail-closed against mathematical, statistical,
/// schema, and cryptographic-format invariants.
pub fn validate_record(rec: &TrialproofRecord, strict: bool) -> ValidationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    if rec.schema != TRIALPROOF_SCHEMA {
        errors.push(format!(
            "schema must be '{TRIALPROOF_SCHEMA}', got '{}'",
            rec.schema
        ));
    }
    if rec.suite.trim().is_empty() {
        errors.push("suite must be non-empty".to_string());
    }
    if rec.model.trim().is_empty() {
        errors.push("model must be non-empty".to_string());
    }
    if rec.task.trim().is_empty() {
        errors.push("task must be non-empty".to_string());
    }
    if rec.split.trim().is_empty() {
        errors.push("split must be non-empty".to_string());
    }
    if rec.n < MIN_SAMPLE_SIZE {
        errors.push(format!("n={} is below minimum {MIN_SAMPLE_SIZE}", rec.n));
    }
    if rec.vote_n == 0 {
        errors.push("vote_n must be >= 1".to_string());
    }

    // Accuracies must be finite probabilities in [0, 1].
    if !rec.base_accuracy.is_finite() || !(0.0..=1.0).contains(&rec.base_accuracy) {
        errors.push(format!(
            "base_accuracy={} must be finite in [0, 1]",
            rec.base_accuracy
        ));
    }
    if !rec.cand_accuracy.is_finite() || !(0.0..=1.0).contains(&rec.cand_accuracy) {
        errors.push(format!(
            "cand_accuracy={} must be finite in [0, 1]",
            rec.cand_accuracy
        ));
    }

    // Non-negative finite drift checks.
    if let Some(tv) = rec.tv_vs_base
        && (!tv.is_finite() || tv < 0.0 || tv > 1.0)
    {
        errors.push(format!("tv_vs_base={tv} must be finite in [0, 1]"));
    }
    if let Some(kl) = rec.kl_vs_base
        && (!kl.is_finite() || kl < 0.0)
    {
        errors.push(format!("kl_vs_base={kl} must be finite and >= 0"));
    }

    // Pinsker inequality: TV <= sqrt(KL / 2).
    if let (Some(tv), Some(kl)) = (rec.tv_vs_base, rec.kl_vs_base)
        && tv.is_finite()
        && kl.is_finite()
        && tv >= 0.0
        && kl >= 0.0
    {
        let pinsker = (kl / 2.0).sqrt();
        if tv > pinsker + PINSKER_TOL {
            errors.push(format!(
                "Pinsker violation: tv_vs_base={tv:.6} > sqrt(kl_vs_base/2)={pinsker:.6}"
            ));
        }
    }

    // Recompute derived axes and reject silent tampering.
    if rec.base_accuracy.is_finite()
        && rec.cand_accuracy.is_finite()
        && (0.0..=1.0).contains(&rec.base_accuracy)
        && (0.0..=1.0).contains(&rec.cand_accuracy)
    {
        let (exp_delta, exp_err, exp_mal, exp_pinsker) = compute_axes(
            rec.base_accuracy,
            rec.cand_accuracy,
            rec.tv_vs_base,
            rec.kl_vs_base,
        );
        if (rec.delta_pts - exp_delta).abs() > AXIS_TOL {
            errors.push(format!(
                "delta_pts mismatch: got {}, expected {exp_delta:.4}",
                rec.delta_pts
            ));
        }
        if (rec.error_reduction_ratio - exp_err).abs() > AXIS_TOL {
            errors.push(format!(
                "error_reduction_ratio mismatch: got {}, expected {exp_err:.6}",
                rec.error_reduction_ratio
            ));
        }
        if let (Some(got), Some(exp)) = (rec.malleability_per_tv, exp_mal) {
            let tol = (exp.abs() * 1e-3).max(AXIS_TOL);
            if (got - exp).abs() > tol {
                errors.push(format!(
                    "malleability_per_tv mismatch: got {got}, expected {exp:.4}"
                ));
            }
        }
        if let (Some(got), Some(exp)) = (rec.pinsker_looseness_x, exp_pinsker) {
            let tol = (exp.abs() * 2e-3).max(AXIS_TOL);
            if (got - exp).abs() > tol {
                errors.push(format!(
                    "pinsker_looseness_x mismatch: got {got}, expected {exp:.3}"
                ));
            }
        }
    }

    // Launch v1.0 enum metadata checks.
    if let Some(ref region) = rec.region
        && !VALID_REGIONS.contains(&region.as_str())
    {
        errors.push(format!(
            "region='{region}' invalid; expected one of {}",
            VALID_REGIONS.join(", ")
        ));
    }
    if let Some(ref regime) = rec.regime
        && !VALID_REGIMES.contains(&regime.as_str())
    {
        errors.push(format!(
            "regime='{regime}' invalid; expected one of {}",
            VALID_REGIMES.join(", ")
        ));
    }
    if let Some(ref track) = rec.track
        && !VALID_TRACKS.contains(&track.as_str())
    {
        errors.push(format!(
            "track='{track}' invalid; expected one of {}",
            VALID_TRACKS.join(", ")
        ));
    }
    if let Some(ref tier_class) = rec.tier_class
        && !VALID_TIER_CLASSES.contains(&tier_class.as_str())
    {
        errors.push(format!(
            "tier_class='{tier_class}' invalid; expected one of {}",
            VALID_TIER_CLASSES.join(", ")
        ));
    }
    if let Some(ref qfmt) = rec.quant_format
        && !is_valid_quant_format(qfmt)
    {
        errors.push(format!(
            "quant_format='{qfmt}' invalid; expected non-empty ASCII alphanumeric/'-'/'_'"
        ));
    }

    // Pre-RL headroom consistency.
    if let Some(ref h) = rec.pre_rl_headroom {
        if h.k < 2 {
            errors.push(format!("pre_rl_headroom.k={} must be >= 2", h.k));
        }
        if !h.pass_at_1.is_finite() || !(0.0..=1.0).contains(&h.pass_at_1) {
            errors.push("pre_rl_headroom.pass_at_1 must be finite in [0, 1]".to_string());
        }
        if !h.pass_at_k.is_finite() || !(0.0..=1.0).contains(&h.pass_at_k) {
            errors.push("pre_rl_headroom.pass_at_k must be finite in [0, 1]".to_string());
        }
        if h.pass_at_k + 1e-6 < h.pass_at_1 {
            errors.push(format!(
                "pre_rl_headroom: pass_at_k ({}) < pass_at_1 ({})",
                h.pass_at_k, h.pass_at_1
            ));
        }
        let exp_gap = (h.pass_at_k - h.pass_at_1) * 100.0;
        if (h.headroom_gap_pts - exp_gap).abs() > 1e-2 {
            errors.push(format!(
                "pre_rl_headroom.headroom_gap_pts mismatch: got {}, expected {exp_gap:.4}",
                h.headroom_gap_pts
            ));
        }
        if let Some(ent) = h.mean_token_entropy
            && (!ent.is_finite() || ent < 0.0)
        {
            errors.push("pre_rl_headroom.mean_token_entropy must be finite and >= 0".to_string());
        }
    }

    // LR bandwidth sweep consistency.
    if let Some(ref lr) = rec.lr_bandwidth {
        if lr.lrs_tested.is_empty() {
            errors.push("lr_bandwidth.lrs_tested must be non-empty".to_string());
        }
        if lr.lrs_tested.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            errors.push("lr_bandwidth.lrs_tested values must be finite and > 0".to_string());
        }
        if lr.lrs_improved.saturating_add(lr.lrs_diverged) > lr.lrs_tested.len() {
            errors.push(format!(
                "lr_bandwidth: improved ({}) + diverged ({}) exceeds lrs_tested ({})",
                lr.lrs_improved,
                lr.lrs_diverged,
                lr.lrs_tested.len()
            ));
        }
        if !lr.lrs_tested.is_empty() {
            let exp_rate = lr.lrs_improved as f64 / lr.lrs_tested.len() as f64;
            if (lr.survival_rate - exp_rate).abs() > AXIS_TOL {
                errors.push(format!(
                    "lr_bandwidth.survival_rate mismatch: got {}, expected {exp_rate:.4}",
                    lr.survival_rate
                ));
            }
        }
    }

    // Compounding curve monotonic round numbers.
    if let Some(ref curve) = rec.compounding_curve {
        let mut prev_round = 0usize;
        for pt in curve {
            if pt.round == 0 || pt.round <= prev_round {
                errors.push(format!(
                    "compounding_curve rounds must be strictly increasing starting >= 1 (got {} after {prev_round})",
                    pt.round
                ));
            }
            if !pt.cand_accuracy.is_finite() || !(0.0..=1.0).contains(&pt.cand_accuracy) {
                errors.push(format!(
                    "compounding_curve round {} cand_accuracy={} must be finite in [0, 1]",
                    pt.round, pt.cand_accuracy
                ));
            }
            if let Some(tv) = pt.tv_vs_base
                && (!tv.is_finite() || tv < 0.0 || tv > 1.0)
            {
                errors.push(format!(
                    "compounding_curve round {} tv_vs_base={tv} must be finite in [0, 1]",
                    pt.round
                ));
            }
            if let Some(kl) = pt.kl_vs_base
                && (!kl.is_finite() || kl < 0.0)
            {
                errors.push(format!(
                    "compounding_curve round {} kl_vs_base={kl} must be finite and >= 0",
                    pt.round
                ));
            }
            prev_round = pt.round;
        }
    }

    // Quantization fidelity checks.
    if let Some(ref qf) = rec.quantization_fidelity {
        if !qf.quant_accuracy.is_finite() || !(0.0..=1.0).contains(&qf.quant_accuracy) {
            errors
                .push("quantization_fidelity.quant_accuracy must be finite in [0, 1]".to_string());
        }
        if !qf.retention_frac.is_finite() || qf.retention_frac < 0.0 {
            errors.push("quantization_fidelity.retention_frac must be finite and >= 0".to_string());
        }
    }

    // White-box weight-diff card link checks (HTTPS only).
    if let Some(ref sd) = rec.schlieren_diff
        && let Some(ref url) = sd.diff_card_url
        && (!url.starts_with("https://")
            || url.len() <= "https://".len()
            || url.chars().any(char::is_whitespace))
    {
        errors.push(format!(
            "schlieren_diff.diff_card_url='{url}' must be a valid https:// URL"
        ));
    }

    // Throughput positivity checks.
    if let Some(tps) = rec.base_tokens_per_s
        && (!tps.is_finite() || tps <= 0.0)
    {
        errors.push(format!("base_tokens_per_s={tps} must be finite and > 0"));
    }
    if let Some(tps) = rec.cand_tokens_per_s
        && (!tps.is_finite() || tps <= 0.0)
    {
        errors.push(format!("cand_tokens_per_s={tps} must be finite and > 0"));
    }

    // Manifest hash format.
    if let Some(ref manifest) = rec.manifest_sha256 {
        check_hex("manifest_sha256", manifest, 32, &mut errors);
    }
    if let Some(ref att) = rec.attestation_digest_blake3 {
        check_hex("attestation_digest_blake3", att, 32, &mut errors);
    }

    // Paired discordant statistics consistency.
    if let Some(ref ps) = rec.paired_stats {
        if let (Some(w), Some(l)) = (ps.discordant_gain, ps.discordant_loss) {
            if rec.n > 0 && w.saturating_add(l) > rec.n as u64 {
                errors.push(format!(
                    "discordant_gain ({w}) + discordant_loss ({l}) exceeds n ({})",
                    rec.n
                ));
            } else if rec.n >= MIN_SAMPLE_SIZE {
                let net = (w as f64 - l as f64) / rec.n as f64;
                let acc_diff = rec.cand_accuracy - rec.base_accuracy;
                let diff_tol = 2.0 / rec.n as f64 + 1e-3;
                if (net - acc_diff).abs() > diff_tol {
                    errors.push(format!(
                        "paired net gain ({net:.6}) inconsistent with cand_accuracy - base_accuracy ({acc_diff:.6})"
                    ));
                }
                if let Some(z_got) = ps.z {
                    if !z_got.is_finite() {
                        errors.push(format!("paired_stats.z={z_got} must be finite"));
                    } else if let Some(z_exp) = paired_z(w, l, rec.n) {
                        let z_tol = (z_exp.abs() * 1e-2).max(0.02);
                        if (z_got - z_exp).abs() > z_tol {
                            errors.push(format!(
                                "paired_stats.z mismatch: got {z_got:.4}, expected {z_exp:.4}"
                            ));
                        }
                    }
                }
                if let Some(p_got) = ps.mcnemar_p {
                    if !p_got.is_finite() || !(0.0..=1.0).contains(&p_got) {
                        errors.push(format!(
                            "paired_stats.mcnemar_p={p_got} must be finite in [0, 1]"
                        ));
                    } else {
                        let p_exp = mcnemar_exact_p(w, l);
                        let p_ok = if p_exp < 1e-12 {
                            p_got > 0.0 && (p_got.log10() - p_exp.log10()).abs() < 0.25
                        } else {
                            let tol = (p_exp * 0.05).max(1e-6);
                            (p_got - p_exp).abs() <= tol
                        };
                        if !p_ok {
                            errors.push(format!(
                                "paired_stats.mcnemar_p mismatch: got {p_got:.6e}, expected {p_exp:.6e}"
                            ));
                        }
                    }
                }
            }
        }
        if let Some(e) = ps.e_value
            && (!e.is_finite() || e < 0.0)
        {
            errors.push(format!("paired_stats.e_value={e} must be finite and >= 0"));
        }
    } else if !strict {
        warnings.push("missing paired_stats; discordant z/p checks skipped".to_string());
    }

    // Optional cryptographic receipt format + Ed25519 curve point verification.
    if let Some(ref receipt) = rec.receipt {
        if let Some(ref digest) = receipt.artifact_digest_hex {
            check_hex("receipt.artifact_digest_hex", digest, 32, &mut errors);
        }
        if let Some(ref root) = receipt.merkle_root_hex {
            check_hex("receipt.merkle_root_hex", root, 32, &mut errors);
        }
        if let Some(ref pk_hex) = receipt.ring0_pubkey_hex {
            if pk_hex.len() != 64 {
                errors.push(format!(
                    "receipt.ring0_pubkey_hex: expected 64 hex chars (32 bytes), got {}",
                    pk_hex.len()
                ));
            } else {
                match hex::decode(pk_hex) {
                    Ok(bytes) => {
                        let arr: [u8; 32] = bytes.try_into().expect("checked len 32");
                        if VerifyingKey::from_bytes(&arr).is_err() {
                            errors.push(
                                "receipt.ring0_pubkey_hex: bytes are not a valid Ed25519 public key"
                                    .to_string(),
                            );
                        }
                    }
                    Err(_) => errors
                        .push("receipt.ring0_pubkey_hex: invalid hexadecimal encoding".to_string()),
                }
            }
        }
        if let Some(ref sig_hex) = receipt.ring0_signature_hex {
            check_hex("receipt.ring0_signature_hex", sig_hex, 64, &mut errors);
        }
        let has_signing_field = receipt.committed_version.is_some()
            || receipt.artifact_digest_hex.is_some()
            || receipt.merkle_root_hex.is_some()
            || receipt.leaf_index.is_some()
            || receipt.ring0_pubkey_hex.is_some()
            || receipt.ring0_signature_hex.is_some();
        if has_signing_field
            && let Err(msg) = verify_receipt_signature(receipt)
        {
            errors.push(msg);
        }
    }

    // Strict sealed-test submission checks.
    if strict {
        if rec.split != "test" {
            errors.push(format!(
                "strict mode requires split='test', got '{}'",
                rec.split
            ));
        }
        if rec.manifest_sha256.is_none() {
            errors.push("strict mode requires manifest_sha256".to_string());
        }
        if rec.paired_stats.is_none() {
            errors.push("strict mode requires paired_stats".to_string());
        }
    }

    if rec.tv_vs_base.is_none() {
        warnings.push("tv_vs_base is null; excluded from Pareto frontier".to_string());
    }

    ValidationReport::from_lists(strict, errors, warnings)
}
