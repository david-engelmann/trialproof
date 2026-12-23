//! Exact paired statistics, Wilson 95% CIs, Pinsker bounds, grades, and canonical BLAKE3 digests.

use crate::schema::{EnrichedRecord, EvidenceTier, TrialproofRecord};

/// Default z-score multiplier for two-sided 95% confidence intervals.
pub const Z_95: f64 = 1.959_963_984_540_054;

/// Discrete mixture-betting grid matching `durer`'s anytime-valid e-value martingale.
pub const BET_GRID: [f64; 6] = [0.05, 0.10, 0.20, 0.35, 0.50, 0.70];

/// Lanczos approximation to `ln(Gamma(z))` for `z > 0` (zero FFI, pure Rust).
fn lgamma_pos(z: f64) -> f64 {
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if z < 0.5 {
        let sin_pi = (std::f64::consts::PI * z).sin().abs();
        return std::f64::consts::PI.ln() - sin_pi.ln() - lgamma_pos(1.0 - z);
    }
    let z_adj = z - 1.0;
    let mut x = COEFFS[0];
    for (idx, coeff) in COEFFS.iter().enumerate().skip(1) {
        x += coeff / (z_adj + idx as f64);
    }
    let t = z_adj + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z_adj + 0.5) * t.ln() - t + x.ln()
}

/// Wilson score confidence interval for `successes` out of `n` trials.
pub fn wilson_ci(successes: f64, n: usize, z: f64) -> [f64; 2] {
    if n == 0 {
        return [0.0, 1.0];
    }
    let nf = n as f64;
    let p = (successes / nf).clamp(0.0, 1.0);
    let z2 = z * z;
    let denom = 1.0 + z2 / nf;
    let center = (p + z2 / (2.0 * nf)) / denom;
    let half = (z / denom) * ((p * (1.0 - p) / nf) + z2 / (4.0 * nf * nf)).sqrt();
    [
        (center - half).clamp(0.0, 1.0),
        (center + half).clamp(0.0, 1.0),
    ]
}

/// Two-sided exact McNemar p-value under `Binomial(wins + losses, 0.5)`.
pub fn mcnemar_exact_p(wins: u64, losses: u64) -> f64 {
    let n = wins.saturating_add(losses);
    if n == 0 || wins == losses {
        return 1.0;
    }
    let k = wins.min(losses);
    let log_half_n = -(n as f64) * std::f64::consts::LN_2;
    let lgamma_n1 = lgamma_pos((n + 1) as f64);
    let mut tail = 0.0_f64;
    for i in 0..=k {
        let log_pmf =
            lgamma_n1 - lgamma_pos((i + 1) as f64) - lgamma_pos((n - i + 1) as f64) + log_half_n;
        tail += log_pmf.exp();
    }
    (2.0 * tail).clamp(0.0, 1.0)
}

/// Paired Wald z-statistic matching `durer`.
pub fn paired_z(wins: u64, losses: u64, n: usize) -> Option<f64> {
    if n < 2 {
        return None;
    }
    let nf = n as f64;
    let diff = wins as f64 - losses as f64;
    let disc = (wins.saturating_add(losses)) as f64;
    let var_sum = disc - (diff * diff) / nf;
    if var_sum <= 1e-12 {
        if diff.abs() < 1e-12 {
            return Some(0.0);
        }
        return None;
    }
    let se = (var_sum * nf / (nf - 1.0)).sqrt();
    if se <= 1e-12 { None } else { Some(diff / se) }
}

/// Anytime-valid mixture-betting martingale e-value over paired discordant counts `(wins, losses)`.
pub fn paired_e_value(wins: u64, losses: u64) -> f64 {
    if wins == 0 && losses == 0 {
        return 1.0;
    }
    let wf = wins as f64;
    let lf = losses as f64;
    let mut terms = [0.0_f64; BET_GRID.len()];
    let mut max_term = f64::NEG_INFINITY;
    for (idx, &lam) in BET_GRID.iter().enumerate() {
        let log_term = wf * (1.0 + lam).ln() + lf * (1.0 - lam).ln();
        terms[idx] = log_term;
        if log_term > max_term {
            max_term = log_term;
        }
    }
    let sum_exp: f64 = terms.iter().map(|t| (t - max_term).exp()).sum();
    let log_e = max_term + sum_exp.ln() - (BET_GRID.len() as f64).ln();
    log_e.min(700.0).exp()
}

/// Compute the four derived `trialproof-run-v1` axes deterministically.
///
/// Returns `(delta_pts, error_reduction_ratio, malleability_per_tv, pinsker_looseness_x)`.
pub fn compute_axes(
    base_acc: f64,
    cand_acc: f64,
    tv_vs_base: Option<f64>,
    kl_vs_base: Option<f64>,
) -> (f64, f64, Option<f64>, Option<f64>) {
    let delta_pts = (cand_acc - base_acc) * 100.0;
    let headroom = (1.0 - base_acc).max(1e-9);
    let err_ratio = (cand_acc - base_acc) / headroom;
    let malleability = tv_vs_base
        .filter(|&tv| tv.is_finite() && tv > 0.0)
        .map(|tv| delta_pts / tv);
    let pinsker_looseness = match (tv_vs_base, kl_vs_base) {
        (Some(tv), Some(kl)) if tv.is_finite() && tv > 0.0 && kl.is_finite() && kl >= 0.0 => {
            let pinsker = (kl / 2.0).sqrt();
            Some(pinsker / tv)
        }
        _ => None,
    };
    (
        round4(delta_pts),
        round6(err_ratio),
        malleability.map(round4),
        pinsker_looseness.map(round3),
    )
}

/// Compute transparent, deterministic malleability letter grade (`A+`/`A`/`B`/`C`/`D`)
/// from raw gain, error reduction ratio, malleability (`pts/TV`), and retention delta.
pub fn compute_malleability_grade(
    rec: &TrialproofRecord,
    min_ret_delta: Option<f64>,
) -> &'static str {
    if rec.delta_pts <= 0.0 {
        return "D";
    }
    let mal = rec.malleability_per_tv.unwrap_or(0.0);
    let ret_ok = min_ret_delta.is_none_or(|d| d >= -5.0);
    let ret_tight = min_ret_delta.is_none_or(|d| d >= -3.5);
    if mal >= 180.0 && rec.error_reduction_ratio >= 0.15 && ret_ok {
        "A+"
    } else if mal >= 100.0 && rec.error_reduction_ratio >= 0.10 && ret_tight {
        "A"
    } else if mal >= 50.0 && rec.error_reduction_ratio >= 0.05 && ret_ok {
        "B"
    } else if rec.delta_pts > 0.0 {
        "C"
    } else {
        "D"
    }
}

/// Canonical BLAKE3 hex digest of a `TrialproofRecord`.
pub fn record_digest_blake3(rec: &TrialproofRecord) -> String {
    let canonical = serde_json::to_vec(rec).expect("TrialproofRecord is serializable");
    blake3::hash(&canonical).to_hex().to_string()
}

/// Assign deterministic evidence tier from split, manifest hash, paired stats, and receipt.
pub fn classify_tier(rec: &TrialproofRecord) -> EvidenceTier {
    let is_sealed = rec.split == "test" && rec.manifest_sha256.is_some();
    let has_receipt = rec.receipt.as_ref().is_some_and(|r| {
        r.artifact_digest_hex.is_some()
            && r.merkle_root_hex.is_some()
            && r.ring0_pubkey_hex.is_some()
            && r.ring0_signature_hex.is_some()
    });
    let has_paired = rec
        .paired_stats
        .as_ref()
        .is_some_and(|ps| ps.discordant_gain.is_some() && ps.discordant_loss.is_some());
    if is_sealed && has_receipt && has_paired {
        EvidenceTier::VerifiedReceipt
    } else if is_sealed && has_paired {
        EvidenceTier::SealedPaired
    } else {
        EvidenceTier::DevScreening
    }
}

/// Enrich a validated `TrialproofRecord` with Wilson 95% CIs, recomputed stats,
/// retention elasticity, transparent grade, canonical BLAKE3 digest, throughput ratio,
/// and evidence tier.
pub fn enrich_record(rec: TrialproofRecord, source_file: Option<String>) -> EnrichedRecord {
    let digest = record_digest_blake3(&rec);
    let id = rec
        .run_id
        .clone()
        .unwrap_or_else(|| format!("{}-{}-{}", rec.model, rec.task, &digest[..8]));
    let tier = classify_tier(&rec);
    let base_ci95 = wilson_ci(rec.base_accuracy * rec.n as f64, rec.n, Z_95);
    let cand_ci95 = wilson_ci(rec.cand_accuracy * rec.n as f64, rec.n, Z_95);
    let (recomputed_z, recomputed_mcnemar_p, recomputed_e_value) = match rec.paired_stats {
        Some(ref ps) => match (ps.discordant_gain, ps.discordant_loss) {
            (Some(w), Some(l)) => (
                paired_z(w, l, rec.n),
                Some(mcnemar_exact_p(w, l)),
                Some(paired_e_value(w, l)),
            ),
            _ => (None, None, None),
        },
        None => (None, None, None),
    };
    let throughput_ratio = match (rec.cand_tokens_per_s, rec.reference_model.as_ref()) {
        (Some(cand_tps), Some(ref_m)) => ref_m
            .tokens_per_s
            .filter(|&rt| rt > 0.0)
            .map(|rt| round3(cand_tps / rt)),
        _ => None,
    };
    let min_retention_delta_pts = rec.retention.as_ref().and_then(|map| {
        map.values()
            .filter_map(|e| e.delta_pts)
            .reduce(f64::min)
            .map(round4)
    });
    let retention_elasticity = match (min_retention_delta_pts, rec.delta_pts) {
        (Some(min_d), gain) if gain > 1e-6 => Some(round4(min_d / gain)),
        _ => None,
    };
    let malleability_grade = compute_malleability_grade(&rec, min_retention_delta_pts).to_string();

    EnrichedRecord {
        id,
        digest_blake3: digest,
        tier,
        base_ci95: [round6(base_ci95[0]), round6(base_ci95[1])],
        cand_ci95: [round6(cand_ci95[0]), round6(cand_ci95[1])],
        recomputed_z: recomputed_z.map(round4),
        recomputed_mcnemar_p,
        recomputed_e_value,
        throughput_ratio,
        min_retention_delta_pts,
        retention_elasticity,
        malleability_grade,
        on_pareto_frontier: false,
        source_file,
        record: rec,
    }
}

fn round3(x: f64) -> f64 {
    (x * 1e3).round() / 1e3
}

fn round4(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

fn round6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}
