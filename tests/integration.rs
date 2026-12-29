use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use trialproof::TRIALPROOF_SCHEMA;
use trialproof::compare::{compare_twins, compute_crystallization_gaps, compute_pareto_frontier};
use trialproof::dsl::{
    TplValue, eval_tpl1_program, generate_tpl1_dataset, generate_tpl1_v2_examples,
};
use trialproof::render::build_site;
use trialproof::schema::{
    CompoundingRound, EvidenceTier, LrBandwidth, PairedStats, PreRlHeadroom, ReceiptRef,
    SchlierenDiff, TrialproofRecord,
};
use trialproof::stats::{
    classify_tier, compute_axes, enrich_record, mcnemar_exact_p, paired_e_value, paired_z,
    wilson_ci,
};
use trialproof::suite::{compute_matrix_status, load_launch_matrix};
use trialproof::validate::{validate_record, verify_receipt_signature};

fn sample_valid_record() -> TrialproofRecord {
    let base_acc = 0.591416_f64;
    let cand_acc = 0.645494_f64;
    let tv = Some(0.048327_f64);
    let kl = Some(0.300324_f64);
    let (delta_pts, err, mal, pinsker) = compute_axes(base_acc, cand_acc, tv, kl);
    TrialproofRecord {
        schema: TRIALPROOF_SCHEMA.to_string(),
        suite: "suite-v1".to_string(),
        model: "Qwen/Qwen3-1.7B".to_string(),
        task: "text2sql_final_exam".to_string(),
        split: "test".to_string(),
        n: 2330,
        manifest_sha256: Some(
            "c8e55132e6ee545a4ba47f2c765e74114d83fad6bd4a85c6437ae696044da51e".to_string(),
        ),
        base_accuracy: base_acc,
        cand_accuracy: cand_acc,
        delta_pts,
        error_reduction_ratio: err,
        tv_vs_base: tv,
        kl_vs_base: kl,
        malleability_per_tv: mal,
        pinsker_looseness_x: pinsker,
        base_tokens_per_s: Some(257.36),
        cand_tokens_per_s: Some(158.64),
        repair_turns: 0,
        vote_n: 1,
        paired_stats: Some(PairedStats {
            z: paired_z(242, 116, 2330),
            mcnemar_p: Some(mcnemar_exact_p(242, 116)),
            e_value: Some(paired_e_value(242, 116)),
            discordant_gain: Some(242),
            discordant_loss: Some(116),
            promote: Some(true),
        }),
        reference_model: None,
        retention: None,
        receipt: None,
        run_id: Some("sample-run".to_string()),
        framework: Some("durer".to_string()),
        model_variant: Some("base".to_string()),
        params_b: Some(1.7),
        license: Some("Apache-2.0".to_string()),
        provenance_url: None,
        attestation_digest_blake3: None,
        notes: None,
        region: Some("CN".to_string()),
        lab: Some("Alibaba Qwen".to_string()),
        tier_class: Some("tier1_edge_1_4b".to_string()),
        regime: Some("rlvr".to_string()),
        track: Some("open-v1".to_string()),
        pre_rl_headroom: Some(PreRlHeadroom {
            pass_at_1: 0.55,
            pass_at_k: 0.72,
            k: 8,
            headroom_gap_pts: 17.0,
            mean_token_entropy: Some(0.42),
            n: Some(500),
        }),
        lr_bandwidth: Some(LrBandwidth {
            lrs_tested: vec![1e-5, 3e-5, 8e-5],
            lrs_improved: 2,
            lrs_diverged: 0,
            selected_lr: Some(3e-5),
            survival_rate: 0.6667,
        }),
        compounding_curve: Some(vec![
            CompoundingRound {
                round: 1,
                cand_accuracy: 0.62,
                delta_pts: 2.86,
                tv_vs_base: Some(0.03),
                kl_vs_base: Some(0.1),
                promoted: true,
                mean_abs_cosine_interference: None,
            },
            CompoundingRound {
                round: 2,
                cand_accuracy: 0.6455,
                delta_pts: 5.41,
                tv_vs_base: Some(0.0483),
                kl_vs_base: Some(0.3),
                promoted: true,
                mean_abs_cosine_interference: Some(0.12),
            },
        ]),
        schlieren_diff: None,
        quantization_fidelity: None,
        quant_format: Some("bf16".to_string()),
        grader_version: None,
    }
}

#[test]
fn exact_stats_match_final_exam_artifacts() {
    let z = paired_z(242, 116, 2330).expect("paired_z");
    assert!((z - 6.722156).abs() < 1e-3, "got z={z}");

    let p = mcnemar_exact_p(242, 116);
    assert!(
        (p.log10() - 2.470411e-11_f64.log10()).abs() < 0.01,
        "got p={p:e}"
    );

    let e = paired_e_value(242, 116);
    assert!(
        (e.log10() - 1_171_792_685.47_f64.log10()).abs() < 0.01,
        "got e={e:e}"
    );

    let e_r1 = paired_e_value(241, 58);
    assert!(
        (e_r1.log10() - 4.2959658e24_f64.log10()).abs() < 0.01,
        "got e_r1={e_r1:e}"
    );

    let [lo, hi] = wilson_ci(0.5 * 100.0, 100, 1.959_963_984_540_054);
    assert!((lo - 0.4038).abs() < 1e-3 && (hi - 0.5962).abs() < 1e-3);
}

#[test]
fn all_seeded_suite_v1_runs_validate_cleanly() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runs/suite-v1");
    let mut count = 0usize;
    let mut strict_count = 0usize;
    for entry in fs::read_dir(&dir).expect("read runs/suite-v1") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let raw = fs::read_to_string(&path).expect("read json");
        let rec: TrialproofRecord = serde_json::from_str(&raw).expect("parse json");
        let report = validate_record(&rec, false);
        assert!(
            report.valid,
            "failed on {}: {:?}",
            path.display(),
            report.errors
        );
        if rec.split == "test" {
            let strict_report = validate_record(&rec, true);
            assert!(
                strict_report.valid,
                "strict failed on {}: {:?}",
                path.display(),
                strict_report.errors
            );
            strict_count += 1;
        }
        count += 1;
    }
    assert!(count >= 5);
    assert!(strict_count >= 3);
}

#[test]
fn adversarial_validation_rejects_tampering() {
    let base = sample_valid_record();
    assert!(validate_record(&base, true).valid);

    let mut bad_delta = base.clone();
    bad_delta.delta_pts += 0.5;
    assert!(!validate_record(&bad_delta, false).valid);

    let mut bad_region = base.clone();
    bad_region.region = Some("MARS".to_string());
    assert!(!validate_record(&bad_region, false).valid);

    for good_q in ["bf16", "modelopt", "mxfp4", "fp8_e4m3", "awq-4bit"] {
        let mut ok_q = base.clone();
        ok_q.quant_format = Some(good_q.to_string());
        assert!(
            validate_record(&ok_q, false).valid,
            "expected valid quant_format '{good_q}'"
        );
    }
    for bad_q in ["", "bf 16", "mxfp4!", "fp8/e4m3"] {
        let mut inv_q = base.clone();
        inv_q.quant_format = Some(bad_q.to_string());
        assert!(
            !validate_record(&inv_q, false).valid,
            "expected invalid quant_format '{bad_q}'"
        );
    }

    let mut bad_headroom = base.clone();
    if let Some(ref mut h) = bad_headroom.pre_rl_headroom {
        h.headroom_gap_pts = 99.0;
    }
    assert!(!validate_record(&bad_headroom, false).valid);

    let mut bad_lr = base.clone();
    if let Some(ref mut lr) = bad_lr.lr_bandwidth {
        lr.survival_rate = 0.1;
    }
    assert!(!validate_record(&bad_lr, false).valid);

    let mut bad_curve = base.clone();
    if let Some(ref mut c) = bad_curve.compounding_curve {
        c[1].round = 1;
    }
    assert!(!validate_record(&bad_curve, false).valid);

    let mut bad_pinsker = base.clone();
    bad_pinsker.kl_vs_base = Some(0.001);
    bad_pinsker.tv_vs_base = Some(0.1);
    assert!(
        validate_record(&bad_pinsker, false)
            .errors
            .iter()
            .any(|e| e.contains("Pinsker"))
    );

    let mut bad_counts = base.clone();
    if let Some(ref mut ps) = bad_counts.paired_stats {
        ps.discordant_gain = Some(2000);
        ps.discordant_loss = Some(500);
    }
    assert!(!validate_record(&bad_counts, false).valid);

    let mut bad_hex = base.clone();
    bad_hex.receipt = Some(ReceiptRef {
        adapter_id: Some("bad".to_string()),
        committed_version: Some(1),
        artifact_digest_hex: Some("zzzz".to_string()),
        merkle_root_hex: None,
        leaf_index: Some(0),
        ring0_pubkey_hex: Some("00".repeat(31)),
        ring0_signature_hex: Some("ab".repeat(64)),
    });
    assert!(!validate_record(&bad_hex, false).valid);

    // Optional promote stays None when omitted and is not written as false.
    let ps_no_promote: PairedStats =
        serde_json::from_str(r#"{"discordant_gain": 10, "discordant_loss": 2}"#)
            .expect("parse PairedStats without promote");
    assert_eq!(ps_no_promote.promote, None);
    let ps_json = serde_json::to_string(&ps_no_promote).expect("serialize PairedStats");
    assert!(
        !ps_json.contains("promote"),
        "expected omitted promote on re-serialize, got {ps_json}"
    );

    // schlieren_diff.diff_card_url must be https:// when present.
    let mut ok_sd = base.clone();
    ok_sd.schlieren_diff = Some(SchlierenDiff {
        stable_rank: Some(4.2),
        intruder_dims: Some(1),
        max_singular_ratio: Some(1.15),
        diff_card_url: Some("https://example.com/schlieren/card.html".to_string()),
    });
    assert!(validate_record(&ok_sd, false).valid);

    for bad_url in [
        "/home/runner/card.html",
        "./card.html",
        "../card.html",
        "http://example.com/card.html",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "https://",
        "https://example.com/has space.html",
    ] {
        let mut bad_sd = base.clone();
        bad_sd.schlieren_diff = Some(SchlierenDiff {
            stable_rank: None,
            intruder_dims: None,
            max_singular_ratio: None,
            diff_card_url: Some(bad_url.to_string()),
        });
        let rep = validate_record(&bad_sd, false);
        assert!(
            !rep.valid && rep.errors.iter().any(|e| e.contains("diff_card_url")),
            "expected diff_card_url rejection for '{bad_url}', got {:?}",
            rep.errors
        );
    }
}

#[test]
fn tpl1_dsl_is_deterministic_and_self_verifying() {
    let ds1 = generate_tpl1_dataset(42, 25);
    let ds2 = generate_tpl1_dataset(42, 25);
    assert_eq!(ds1.manifest_sha256, ds2.manifest_sha256);
    assert_eq!(ds1.examples.len(), 25);

    for ex in &ds1.examples {
        assert_eq!(ex.test_cases.len(), 5);
        for tc in &ex.test_cases {
            let got = eval_tpl1_program(&ex.reference_program, &tc.input).expect("eval ok");
            assert_eq!(got, tc.expected);
        }
    }

    let mut rec = BTreeMap::new();
    rec.insert("score".to_string(), TplValue::Int(85));
    rec.insert("age".to_string(), TplValue::Int(30));
    rec.insert("amount".to_string(), TplValue::Int(100));
    rec.insert("tier".to_string(), TplValue::Str("gold".to_string()));
    rec.insert("region".to_string(), TplValue::Str("eu".to_string()));
    rec.insert("flagged".to_string(), TplValue::Bool(false));
    let out = eval_tpl1_program(
        "WHEN flagged == true => SET 0; WHEN score >= 80 AND tier == gold => MUL 3; ELSE => CLAMP 10 200",
        &rec,
    )
    .expect("eval custom");
    assert_eq!(out, TplValue::Int(300));
    assert!(eval_tpl1_program("WHEN score >= 50 => SET 1", &rec).is_err());
}

#[test]
fn launch_matrix_status_and_pareto_gap() {
    let suite_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("suites/suite-v1-launch.json");
    let matrix = load_launch_matrix(&suite_path).expect("load matrix");
    assert_eq!(matrix.models.len(), 23);

    let mut base_rec = sample_valid_record();
    base_rec.run_id = Some("base-r".to_string());
    base_rec.model_variant = Some("base".to_string());
    base_rec.tv_vs_base = Some(0.05);
    base_rec.delta_pts = 8.0;
    base_rec.cand_accuracy = base_rec.base_accuracy + 0.08;
    let (_, err, mal, pk) = compute_axes(
        base_rec.base_accuracy,
        base_rec.cand_accuracy,
        base_rec.tv_vs_base,
        base_rec.kl_vs_base,
    );
    base_rec.error_reduction_ratio = err;
    base_rec.malleability_per_tv = mal;
    base_rec.pinsker_looseness_x = pk;

    let mut inst_rec = base_rec.clone();
    inst_rec.model = "Qwen/Qwen3-1.7B-Instruct".to_string();
    inst_rec.model_variant = Some("instruct".to_string());
    inst_rec.run_id = Some("inst-r".to_string());
    inst_rec.tv_vs_base = Some(0.07);
    inst_rec.delta_pts = 3.0;
    inst_rec.cand_accuracy = inst_rec.base_accuracy + 0.03;
    let (_, err2, mal2, pk2) = compute_axes(
        inst_rec.base_accuracy,
        inst_rec.cand_accuracy,
        inst_rec.tv_vs_base,
        inst_rec.kl_vs_base,
    );
    inst_rec.error_reduction_ratio = err2;
    inst_rec.malleability_per_tv = mal2;
    inst_rec.pinsker_looseness_x = pk2;

    let e_base = enrich_record(base_rec, None);
    let e_inst = enrich_record(inst_rec, None);
    let status = compute_matrix_status(&matrix, std::slice::from_ref(&e_base));
    assert_eq!(status.covered_models, 1);
    assert_eq!(status.queued_models, matrix.models.len() - 1);
    assert!(compare_twins(&e_base, &e_inst).crystallization_gap > 0.1);
    assert_eq!(
        compute_crystallization_gaps(&[e_base.clone(), e_inst.clone()]).len(),
        1
    );
    assert_eq!(
        compute_pareto_frontier(&[e_base, e_inst]),
        vec!["base-r".to_string()]
    );
}

#[test]
fn build_site_produces_six_zero_cdn_svgs() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let summary = build_site(
        &root.join("runs/suite-v1"),
        tmp.path(),
        Some(&root.join("suites/suite-v1-launch.json")),
    )
    .expect("build_site");
    assert!(summary.record_count >= 5);
    assert!(summary.pareto_count >= 1);

    for rel in [
        "index.html",
        "data.json",
        "assets/malleability-frontier.svg",
        "assets/scaling-curve.svg",
        "assets/gain-ladder.svg",
        "assets/region-matrix.svg",
        "assets/crystallization-headroom.svg",
        "assets/profile-card.svg",
    ] {
        let p = tmp.path().join(rel);
        assert!(p.is_file(), "missing {}", p.display());
        let text = fs::read_to_string(&p).expect("read artifact");
        for forbidden in [
            "https://cdn",
            "http://cdn",
            "fonts.googleapis.com",
            "fonts.gstatic.com",
            "unpkg.com",
            "jsdelivr.net",
            "<script src=\"http",
        ] {
            assert!(
                !text.contains(forbidden),
                "found external CDN reference '{forbidden}' in {rel}"
            );
        }
    }

    let scaling = fs::read_to_string(tmp.path().join("assets/scaling-curve.svg"))
        .expect("read scaling-curve.svg");
    for needle in [
        "bf16",
        "modelopt",
        "mxfp4",
        "Qwen3/3.5",
        "Gemma 4",
        "polygon",
    ] {
        assert!(
            scaling.contains(needle),
            "scaling-curve.svg missing '{needle}'"
        );
    }

    let card = fs::read_to_string(tmp.path().join("assets/profile-card.svg"))
        .expect("read profile-card.svg");
    for needle in [
        "viewBox=\"0 0 880 236\"",
        "/23",
        "GEMMA 4 4B → 12B",
        "+95.5 pp",
    ] {
        assert!(card.contains(needle), "profile-card.svg missing '{needle}'");
    }

    let html = fs::read_to_string(tmp.path().join("index.html")).expect("read index.html");
    for needle in [
        "regime-filter",
        "gap-rows",
        "Crystallization Gaps",
        "modelopt",
        "mxfp4",
        "verdict-badge",
        "KL vs. Base",
        "Promoted",
        "Gate Veto",
        "matrixVramByModel",
    ] {
        assert!(html.contains(needle), "index.html missing '{needle}'");
    }
}

fn svg_attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!(r#"{name}=""#);
    let start = attrs.find(&needle)? + needle.len();
    let rest = &attrs[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn xml_unescape_basic(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

fn parse_pt_label_boxes(svg: &str) -> Vec<(String, f64, f64, f64, f64)> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(pos) = rest.find("<text ") {
        rest = &rest[pos + 6..];
        let Some(tag_end) = rest.find('>') else {
            break;
        };
        let attrs = &rest[..tag_end];
        rest = &rest[tag_end + 1..];
        let Some(close) = rest.find("</text>") else {
            break;
        };
        let raw_text = &rest[..close];
        rest = &rest[close + 7..];
        if !attrs.contains(r#"class="pt-label""#) {
            continue;
        }
        let tx: f64 = svg_attr(attrs, "x").expect("x").parse().expect("x f64");
        let ty: f64 = svg_attr(attrs, "y").expect("y").parse().expect("y f64");
        let fs: f64 = svg_attr(attrs, "font-size")
            .expect("font-size")
            .parse()
            .expect("fs f64");
        let anchor = svg_attr(attrs, "text-anchor").unwrap_or("start");
        let text = xml_unescape_basic(raw_text);
        let w = text.chars().count() as f64 * fs * 0.59 + 2.0;
        let h = fs * 1.18;
        let (x0, x1) = match anchor {
            "end" => (tx - w, tx),
            "middle" => (tx - w / 2.0, tx + w / 2.0),
            _ => (tx, tx + w),
        };
        let y0 = ty - h * 0.82;
        let y1 = ty + h * 0.18;
        out.push((text, x0, y0, x1, y1));
    }
    out
}

#[test]
fn rendered_svg_point_labels_have_zero_overlaps() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    build_site(
        &root.join("runs/suite-v1"),
        tmp.path(),
        Some(&root.join("suites/suite-v1-launch.json")),
    )
    .expect("build_site");

    for (rel, min_labels) in [
        ("assets/malleability-frontier.svg", 30),
        ("assets/scaling-curve.svg", 20),
    ] {
        let svg = fs::read_to_string(tmp.path().join(rel)).expect("read svg");
        let boxes = parse_pt_label_boxes(&svg);
        assert!(
            boxes.len() >= min_labels,
            "{rel}: expected >= {min_labels} point labels, got {}",
            boxes.len()
        );
        let mut overlaps = Vec::new();
        for i in 0..boxes.len() {
            for j in (i + 1)..boxes.len() {
                let a = &boxes[i];
                let b = &boxes[j];
                let ox = a.3.min(b.3) - a.1.max(b.1);
                let oy = a.4.min(b.4) - a.2.max(b.2);
                if ox > 0.0 && oy > 0.0 {
                    overlaps.push(format!("'{}' vs '{}' ({ox:.1}x{oy:.1})", a.0, b.0));
                }
            }
        }
        assert!(
            overlaps.is_empty(),
            "{rel}: found {} overlapping label pair(s): {}",
            overlaps.len(),
            overlaps.join("; ")
        );
    }
}

#[test]
fn doctor_cli_passes_and_detects_stale_docs() {
    let bin = env!("CARGO_BIN_EXE_trialproof");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let ok = std::process::Command::new(bin)
        .args([
            "doctor",
            "--runs",
            root.join("runs/suite-v1").to_str().expect("utf8"),
            "--out",
            root.join("docs").to_str().expect("utf8"),
            "--suite",
            root.join("suites/suite-v1-launch.json")
                .to_str()
                .expect("utf8"),
        ])
        .output()
        .expect("run trialproof doctor");
    assert!(
        ok.status.success(),
        "doctor failed: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(String::from_utf8_lossy(&ok.stdout).contains("DOCTOR_OK"));

    let tmp = tempfile::tempdir().expect("tempdir");
    let stale = std::process::Command::new(bin)
        .args([
            "doctor",
            "--runs",
            root.join("runs/suite-v1").to_str().expect("utf8"),
            "--out",
            tmp.path().to_str().expect("utf8"),
            "--suite",
            root.join("suites/suite-v1-launch.json")
                .to_str()
                .expect("utf8"),
        ])
        .output()
        .expect("run trialproof doctor stale");
    assert!(!stale.status.success());
}

#[test]
fn receipt_ed25519_verification_accepts_real_and_rejects_forged() {
    let real_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("runs/suite-v1/qwen3-1.7b_text2sql-final-exam_durer-v1.json");
    let raw = fs::read_to_string(&real_path).expect("read real receipt record");
    let rec: TrialproofRecord = serde_json::from_str(&raw).expect("parse real receipt record");

    let real_receipt = rec.receipt.as_ref().expect("receipt present");
    assert_eq!(real_receipt.committed_version, Some(1));
    assert_eq!(real_receipt.leaf_index, Some(0));
    assert!(
        verify_receipt_signature(real_receipt).is_ok(),
        "real receipt failed verification: {:?}",
        verify_receipt_signature(real_receipt)
    );
    assert!(validate_record(&rec, true).valid);
    assert_eq!(classify_tier(&rec), EvidenceTier::VerifiedReceipt);

    // Issue #5 PoC: forged zero signature & tampered merkle root.
    let mut forged = rec.clone();
    if let Some(ref mut r) = forged.receipt {
        r.ring0_signature_hex = Some("0".repeat(128));
        r.merkle_root_hex = Some("1".repeat(64));
    }
    assert!(verify_receipt_signature(forged.receipt.as_ref().unwrap()).is_err());
    let strict_rep = validate_record(&forged, true);
    assert!(!strict_rep.valid, "forged receipt must fail validate --strict");
    assert!(!validate_record(&forged, false).valid);
    assert_ne!(
        classify_tier(&forged),
        EvidenceTier::VerifiedReceipt,
        "forged receipt must never receive VerifiedReceipt tier"
    );
    assert_eq!(classify_tier(&forged), EvidenceTier::SealedPaired);

    // Missing committed_version / leaf_index must also fail and downgrade tier.
    let mut missing_meta = rec.clone();
    if let Some(ref mut r) = missing_meta.receipt {
        r.committed_version = None;
        r.leaf_index = None;
    }
    assert!(!validate_record(&missing_meta, true).valid);
    assert_eq!(classify_tier(&missing_meta), EvidenceTier::SealedPaired);
}

#[test]
fn tpl1_v2_blocks_all_single_rule_omissions() {
    let (rows, manifest) = generate_tpl1_v2_examples(3003, 500);
    assert_eq!(rows.len(), 500);
    assert_eq!(manifest.len(), 64);

    let mut questions_accepting_missing = 0usize;
    let mut programs_passing_missing = 0usize;
    let mut total_tried = 0usize;

    for row in &rows {
        assert_eq!(row.task, "tpl1_novel_dsl_v2");
        assert!(row.id.starts_with("tpl1v2-3003-"));
        assert!(
            row.test_cases.len() == 10 || row.test_cases.len() == 9,
            "unexpected case count {} for {}",
            row.test_cases.len(),
            row.id
        );
        // Reference program must pass every test case.
        for tc in &row.test_cases {
            let got = eval_tpl1_program(&row.reference_program, &tc.input).expect("eval ref");
            assert_eq!(got, tc.expected);
        }

        let parts: Vec<&str> = row
            .reference_program
            .split(';')
            .map(str::trim)
            .collect();
        assert_eq!(parts.len(), 4);

        let mut any_hit = false;
        for omit in 0..3 {
            let mut kept = Vec::with_capacity(3);
            for (j, part) in parts.iter().enumerate() {
                if j != omit {
                    kept.push(*part);
                }
            }
            let mutant = kept.join("; ");
            let all_pass = row.test_cases.iter().all(|tc| {
                eval_tpl1_program(&mutant, &tc.input)
                    .map(|v| v == tc.expected)
                    .unwrap_or(false)
            });
            if all_pass {
                any_hit = true;
                programs_passing_missing += 1;
            }
            total_tried += 1;
        }
        if any_hit {
            questions_accepting_missing += 1;
        }
    }

    assert_eq!(total_tried, 1500);
    assert_eq!(
        questions_accepting_missing, 0,
        "{questions_accepting_missing} of 500 questions accepted a 1-rule-deleted program"
    );
    assert_eq!(
        programs_passing_missing, 0,
        "{programs_passing_missing} of 1500 1-rule-deleted programs passed"
    );
}
