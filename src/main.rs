use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use trialproof::compare::{compare_twins, compute_crystallization_gaps, compute_pareto_frontier};
use trialproof::dsl::{
    TplTestCase, TplValue, eval_tpl1_program, generate_tpl1_dataset, generate_tpl1_v2_dataset,
};
use trialproof::render::build_site;
use trialproof::schema::{EnrichedRecord, LeaderboardIndex, TrialproofRecord};
use trialproof::stats::{enrich_record, record_digest_blake3};
use trialproof::suite::{compute_matrix_status, load_launch_matrix};
use trialproof::validate::validate_record;
use trialproof::{DEFAULT_SUITE, TRIALPROOF_SCHEMA};

#[derive(Parser)]
#[command(
    name = "trialproof",
    version,
    about = "Open-weight model malleability and refinability benchmark validator, TPL-1 DSL engine, and zero-CDN leaderboard"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate a `trialproof-run-v1` JSON file or directory of JSON files.
    Validate {
        path: PathBuf,
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        json: bool,
    },
    /// Validate and copy a `trialproof-run-v1` JSON record into a runs directory.
    Ingest {
        file: PathBuf,
        #[arg(long, default_value = "runs/suite-v1")]
        dest: PathBuf,
        #[arg(long)]
        strict: bool,
    },
    /// Print a ranked leaderboard table or JSON index from a runs directory.
    Leaderboard {
        #[arg(default_value = "runs/suite-v1")]
        runs_dir: PathBuf,
        #[arg(long, default_value = "malleability")]
        sort: String,
        #[arg(long)]
        suite: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Compare two `trialproof-run-v1` JSON files (including Crystallization Gap).
    Compare {
        a: PathBuf,
        b: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Show live coverage across the two-tier CN / US / EU launch matrix.
    Matrix {
        #[arg(long, default_value = "suites/suite-v1-launch.json")]
        suite: PathBuf,
        #[arg(long, default_value = "runs/suite-v1")]
        runs: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Deterministic zero-contamination `TPL-1` policy DSL tools.
    Dsl {
        #[command(subcommand)]
        sub: DslCommands,
    },
    /// Build the self-contained, zero-CDN static leaderboard site.
    BuildSite {
        #[arg(long, default_value = "runs/suite-v1")]
        runs: PathBuf,
        #[arg(long, default_value = "docs")]
        out: PathBuf,
        #[arg(long)]
        suite: Option<PathBuf>,
    },
    /// Print the canonical `trialproof-run-v1` contract metadata as JSON.
    Schema,
    /// Check all records, verify `docs/` matches a fresh build byte-for-byte, and scan zero-CDN.
    Doctor {
        #[arg(long, default_value = "runs/suite-v1")]
        runs: PathBuf,
        #[arg(long, default_value = "docs")]
        out: PathBuf,
        #[arg(long, default_value = "suites/suite-v1-launch.json")]
        suite: PathBuf,
    },
}

#[derive(Subcommand)]
enum DslCommands {
    /// Generate a deterministic sealed `TPL-1` JSONL dataset + SHA-256 manifest.
    Generate {
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 200)]
        count: usize,
        #[arg(long, default_value = "v1")]
        version: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        manifest: Option<PathBuf>,
    },
    /// Evaluate a `TPL-1` program against JSON test cases.
    Eval {
        #[arg(long)]
        program: String,
        #[arg(long)]
        cases: String,
    },
}

fn collect_json_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    if !path.is_dir() {
        return Err(format!("path does not exist: {}", path.display()));
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(path).map_err(|e| format!("read_dir {}: {e}", path.display()))? {
        let entry = entry.map_err(|e| format!("dir entry error: {e}"))?;
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("json") {
            files.push(p);
        }
    }
    files.sort();
    Ok(files)
}

fn load_record(path: &Path) -> Result<TrialproofRecord, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))
}

fn load_enriched_records(dir: &Path) -> Result<Vec<EnrichedRecord>, String> {
    let files = collect_json_files(dir)?;
    let mut records = Vec::with_capacity(files.len());
    for file in files {
        let rec = load_record(&file)?;
        let report = validate_record(&rec, false);
        if !report.valid {
            return Err(format!(
                "invalid record {}: {}",
                file.display(),
                report.errors.join("; ")
            ));
        }
        let source = file
            .file_name()
            .and_then(|s| s.to_str())
            .map(ToOwned::to_owned);
        records.push(enrich_record(rec, source));
    }
    Ok(records)
}

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '.' || ch == '-' {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Validate { path, strict, json } => {
            let files = collect_json_files(&path)?;
            if files.is_empty() {
                return Err(format!("no .json files found under {}", path.display()));
            }
            let mut failed = 0usize;
            let mut results = Vec::new();
            for file in &files {
                let rec = load_record(file)?;
                let report = validate_record(&rec, strict);
                if !report.valid {
                    failed += 1;
                }
                if json {
                    results.push(serde_json::json!({
                        "file": file.display().to_string(),
                        "digest_blake3": record_digest_blake3(&rec),
                        "report": report,
                    }));
                } else {
                    let status = if report.valid { "OK" } else { "FAIL" };
                    println!(
                        "[{status}] {} ({} · {} · n={})",
                        file.display(),
                        rec.model,
                        rec.split,
                        rec.n
                    );
                    for w in &report.warnings {
                        println!("  warn: {w}");
                    }
                    for e in &report.errors {
                        println!("  error: {e}");
                    }
                }
            }
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&results).expect("serialize")
                );
            } else {
                println!(
                    "Validated {} file(s): {} passed, {} failed (strict={strict})",
                    files.len(),
                    files.len() - failed,
                    failed
                );
            }
            if failed > 0 {
                return Err(format!("{failed} record(s) failed validation"));
            }
            Ok(())
        }
        Commands::Ingest { file, dest, strict } => {
            let rec = load_record(&file)?;
            let report = validate_record(&rec, strict);
            if !report.valid {
                return Err(format!(
                    "refusing to ingest invalid record: {}",
                    report.errors.join("; ")
                ));
            }
            let digest = record_digest_blake3(&rec);
            fs::create_dir_all(&dest).map_err(|e| format!("mkdir {}: {e}", dest.display()))?;
            let fname = if let Some(ref run_id) = rec.run_id {
                format!("{}.json", sanitize_slug(run_id))
            } else {
                format!(
                    "{}_{}_{}_{}.json",
                    sanitize_slug(&rec.model),
                    sanitize_slug(&rec.task),
                    sanitize_slug(&rec.split),
                    &digest[..8]
                )
            };
            let out_path = dest.join(fname);
            let serialized = serde_json::to_string_pretty(&rec).expect("serialize") + "\n";
            fs::write(&out_path, serialized)
                .map_err(|e| format!("write {}: {e}", out_path.display()))?;
            println!("Ingested {} (blake3={})", out_path.display(), &digest[..16]);
            Ok(())
        }
        Commands::Leaderboard {
            runs_dir,
            sort,
            suite,
            json,
        } => {
            let mut records = load_enriched_records(&runs_dir)?;
            let pareto = compute_pareto_frontier(&records);
            let gaps = compute_crystallization_gaps(&records);
            let launch_matrix = match suite {
                Some(ref sp) => Some(compute_matrix_status(&load_launch_matrix(sp)?, &records)),
                None => None,
            };
            match sort.as_str() {
                "gain" => records.sort_by(|a, b| b.record.delta_pts.total_cmp(&a.record.delta_pts)),
                "err" => records.sort_by(|a, b| {
                    b.record
                        .error_reduction_ratio
                        .total_cmp(&a.record.error_reduction_ratio)
                }),
                "tv" => records.sort_by(|a, b| {
                    a.record
                        .tv_vs_base
                        .unwrap_or(f64::INFINITY)
                        .total_cmp(&b.record.tv_vs_base.unwrap_or(f64::INFINITY))
                }),
                "speed" => records.sort_by(|a, b| {
                    b.record
                        .cand_tokens_per_s
                        .unwrap_or(0.0)
                        .total_cmp(&a.record.cand_tokens_per_s.unwrap_or(0.0))
                }),
                "n" => records.sort_by_key(|a| std::cmp::Reverse(a.record.n)),
                _ => records.sort_by(|a, b| {
                    b.record
                        .malleability_per_tv
                        .unwrap_or(f64::NEG_INFINITY)
                        .total_cmp(&a.record.malleability_per_tv.unwrap_or(f64::NEG_INFINITY))
                }),
            }
            let suite_name = records
                .first()
                .map(|r| r.record.suite.clone())
                .unwrap_or_else(|| DEFAULT_SUITE.to_string());
            let index =
                LeaderboardIndex::from_records(suite_name, records, pareto, gaps, launch_matrix);
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&index).expect("serialize")
                );
            } else {
                println!(
                    "{:<22} {:<4} {:<19} {:<5} {:>5} {:>16} {:>8} {:>7} {:>7} {:>9} {:>3} {:<9}  {:<16}",
                    "MODEL",
                    "REG",
                    "TASK",
                    "SPLIT",
                    "N",
                    "BASE -> CAND",
                    "GAIN",
                    "ERR",
                    "TV",
                    "MAL(d/TV)",
                    "GRD",
                    "GATE",
                    "TIER"
                );
                println!("{}", "-".repeat(144));
                for er in &index.records {
                    let r = &er.record;
                    let tv_s = r
                        .tv_vs_base
                        .map(|v| format!("{v:.4}"))
                        .unwrap_or_else(|| "-".to_string());
                    let mal_s = r
                        .malleability_per_tv
                        .map(|v| format!("{v:.1}"))
                        .unwrap_or_else(|| "-".to_string());
                    let gate_s = match r.paired_stats.as_ref().and_then(|ps| ps.promote) {
                        Some(true) => "Promoted",
                        Some(false) => "Gate Veto",
                        None => "—",
                    };
                    let star = if er.on_pareto_frontier { "*" } else { " " };
                    println!(
                        "{:<22} {:<4} {:<19} {:<5} {:>5} {:>6.2}%->{:>6.2}% {:>+7.2} {:>6.1}% {:>7} {:>8}{star} {:>3} {:<9}  {:<16}",
                        truncate(&r.model, 22),
                        r.region.as_deref().unwrap_or("-"),
                        truncate(&r.task, 19),
                        truncate(&r.split, 5),
                        r.n,
                        r.base_accuracy * 100.0,
                        r.cand_accuracy * 100.0,
                        r.delta_pts,
                        r.error_reduction_ratio * 100.0,
                        tv_s,
                        mal_s,
                        er.malleability_grade,
                        gate_s,
                        er.tier.display_label()
                    );
                }
                println!(
                    "\nTotal: {} run(s) ({} verified receipt, {} sealed paired, {} dev screening) · * = Pareto frontier",
                    index.record_count,
                    index.verified_receipt_count,
                    index.sealed_paired_count,
                    index.dev_screening_count
                );
            }
            Ok(())
        }
        Commands::Compare { a, b, json } => {
            let ea = enrich_record(
                load_record(&a)?,
                a.file_name()
                    .and_then(|s| s.to_str())
                    .map(ToOwned::to_owned),
            );
            let eb = enrich_record(
                load_record(&b)?,
                b.file_name()
                    .and_then(|s| s.to_str())
                    .map(ToOwned::to_owned),
            );
            let cmp = compare_twins(&ea, &eb);
            if json {
                println!("{}", serde_json::to_string_pretty(&cmp).expect("serialize"));
            } else {
                println!("Compare A ({}) vs B ({})", cmp.a_id, cmp.b_id);
                println!(
                    "  Gain delta (A - B):        {:+.4} pts",
                    cmp.delta_pts_diff
                );
                println!(
                    "  Post-RL acc delta (A - B): {:+.4} pts",
                    cmp.cand_accuracy_diff_pts
                );
                println!("  ERR delta (A - B):         {:+.6}", cmp.err_diff);
                if let Some(m) = cmp.malleability_diff {
                    println!("  Malleability delta:        {m:+.4} pts/TV");
                }
                if let Some(tv) = cmp.tv_diff {
                    println!("  TV drift delta:            {tv:+.6}");
                }
                if let Some(r) = cmp.cand_tps_ratio {
                    println!("  Throughput ratio (A / B):  {r:.3}x");
                }
                println!(
                    "  Crystallization gap:       {:+.6}",
                    cmp.crystallization_gap
                );
            }
            Ok(())
        }
        Commands::Matrix { suite, runs, json } => {
            let matrix = load_launch_matrix(&suite)?;
            let records = if runs.is_dir() {
                load_enriched_records(&runs)?
            } else {
                Vec::new()
            };
            let status = compute_matrix_status(&matrix, &records);
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&status).expect("serialize")
                );
            } else {
                println!(
                    "Launch Matrix '{}' — {}/{} models covered ({} queued)",
                    status.suite, status.covered_models, status.total_models, status.queued_models
                );
                println!(
                    "{:<38} {:<4} {:<22} {:<9} {:<10} {:>5} {:>8}",
                    "MODEL", "REG", "TIER", "VARIANT", "LICENSE", "RUNS", "STATUS"
                );
                println!("{}", "-".repeat(106));
                for row in &status.rows {
                    println!(
                        "{:<38} {:<4} {:<22} {:<9} {:<10} {:>5} {:>16}",
                        truncate(&row.spec.model, 38),
                        row.spec.region,
                        row.spec.tier_class,
                        row.spec.variant,
                        row.spec.license,
                        row.run_count,
                        row.status
                    );
                }
            }
            Ok(())
        }
        Commands::Dsl { sub } => match sub {
            DslCommands::Generate {
                seed,
                count,
                version,
                out,
                manifest,
            } => {
                let ds = match version.as_str() {
                    "v1" => generate_tpl1_dataset(seed, count),
                    "v2" => generate_tpl1_v2_dataset(seed, count),
                    other => {
                        return Err(format!(
                            "unsupported --version '{other}'; expected 'v1' or 'v2'"
                        ));
                    }
                };
                if let Some(parent) = out.parent()
                    && !parent.as_os_str().is_empty()
                {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
                }
                let mut buf = String::new();
                for ex in &ds.examples {
                    buf.push_str(&serde_json::to_string(ex).expect("serialize"));
                    buf.push('\n');
                }
                fs::write(&out, buf).map_err(|e| format!("write {}: {e}", out.display()))?;
                if let Some(mp) = manifest {
                    let meta = serde_json::json!({
                        "schema": ds.schema,
                        "language": ds.language,
                        "seed": ds.seed,
                        "count": ds.count,
                        "manifest_sha256": ds.manifest_sha256,
                        "out": out.display().to_string(),
                    });
                    fs::write(
                        &mp,
                        serde_json::to_string_pretty(&meta).expect("serialize") + "\n",
                    )
                    .map_err(|e| format!("write {}: {e}", mp.display()))?;
                }
                println!(
                    "Generated {} TPL-1 examples at {} (seed={seed}, manifest_sha256={})",
                    ds.count,
                    out.display(),
                    ds.manifest_sha256
                );
                Ok(())
            }
            DslCommands::Eval { program, cases } => {
                let parsed: Vec<TplTestCase> = serde_json::from_str(&cases)
                    .or_else(|_| {
                        serde_json::from_str::<Vec<BTreeMap<String, TplValue>>>(&cases).map(|v| {
                            v.into_iter()
                                .map(|input| TplTestCase {
                                    input,
                                    expected: TplValue::Int(0),
                                })
                                .collect()
                        })
                    })
                    .map_err(|e| format!("invalid --cases JSON: {e}"))?;
                let mut results = Vec::with_capacity(parsed.len());
                for tc in &parsed {
                    let got = eval_tpl1_program(&program, &tc.input)?;
                    results.push(got);
                }
                println!(
                    "{}",
                    serde_json::to_string_pretty(&results).expect("serialize")
                );
                Ok(())
            }
        },
        Commands::BuildSite { runs, out, suite } => {
            let summary = build_site(&runs, &out, suite.as_deref())?;
            println!(
                "Built zero-CDN site at {} ({} run(s), {} Pareto frontier, {} crystallization gap(s))",
                summary.out_dir.display(),
                summary.record_count,
                summary.pareto_count,
                summary.gap_count
            );
            for path in &summary.files_written {
                println!("  wrote {}", path.display());
            }
            Ok(())
        }
        Commands::Schema => {
            let doc = serde_json::json!({
                "schema": TRIALPROOF_SCHEMA,
                "default_suite": DEFAULT_SUITE,
                "min_sample_size": trialproof::validate::MIN_SAMPLE_SIZE,
                "required_fields": [
                    "schema", "suite", "model", "task", "split", "n",
                    "base_accuracy", "cand_accuracy", "delta_pts", "error_reduction_ratio"
                ],
                "optional_fields": [
                    "manifest_sha256", "tv_vs_base", "kl_vs_base",
                    "malleability_per_tv", "pinsker_looseness_x",
                    "base_tokens_per_s", "cand_tokens_per_s",
                    "repair_turns", "vote_n", "paired_stats",
                    "reference_model", "retention", "receipt",
                    "run_id", "framework", "model_variant", "params_b",
                    "license", "provenance_url", "attestation_digest_blake3", "notes",
                    "region", "lab", "tier_class", "regime", "track",
                    "pre_rl_headroom", "lr_bandwidth", "compounding_curve",
                    "schlieren_diff", "quantization_fidelity", "quant_format", "grader_version"
                ],
                "evidence_tiers": ["verified_receipt", "sealed_paired", "dev_screening"],
                "regions": trialproof::validate::VALID_REGIONS,
                "regimes": trialproof::validate::VALID_REGIMES,
                "tracks": trialproof::validate::VALID_TRACKS,
                "tier_classes": trialproof::validate::VALID_TIER_CLASSES,
                "zero_contamination_dsl": "TPL-1"
            });
            println!("{}", serde_json::to_string_pretty(&doc).expect("serialize"));
            Ok(())
        }
        Commands::Doctor { runs, out, suite } => {
            let files = collect_json_files(&runs)?;
            if files.is_empty() {
                return Err(format!("no .json files found under {}", runs.display()));
            }
            for file in &files {
                let rec = load_record(file)?;
                let report = validate_record(&rec, false);
                if !report.valid {
                    return Err(format!(
                        "invalid record {}: {}",
                        file.display(),
                        report.errors.join("; ")
                    ));
                }
            }
            let tmp_dir =
                std::env::temp_dir().join(format!("trialproof-doctor-{}", std::process::id()));
            let _ = fs::remove_dir_all(&tmp_dir);
            let suite_opt = suite.is_file().then_some(suite.as_path());
            let summary = build_site(&runs, &tmp_dir, suite_opt)?;
            let expected_rels = [
                "index.html",
                "data.json",
                "assets/malleability-frontier.svg",
                "assets/gain-ladder.svg",
                "assets/region-matrix.svg",
                "assets/crystallization-headroom.svg",
                "assets/scaling-curve.svg",
                "assets/profile-card.svg",
            ];
            let forbidden_cdns = [
                "https://cdn",
                "http://cdn",
                "fonts.googleapis.com",
                "fonts.gstatic.com",
                "unpkg.com",
                "jsdelivr.net",
                "<script src=\"http",
            ];
            let mut errs = Vec::new();
            for rel in expected_rels {
                let built = fs::read_to_string(tmp_dir.join(rel))
                    .map_err(|e| format!("read fresh {rel}: {e}"))?;
                for bad in forbidden_cdns {
                    if built.contains(bad) {
                        errs.push(format!("external CDN '{bad}' detected in {rel}"));
                    }
                }
                let on_disk_path = out.join(rel);
                match fs::read_to_string(&on_disk_path) {
                    Ok(disk) if disk == built => {}
                    Ok(_) => errs.push(format!(
                        "{} is out of sync with fresh build (run build-site)",
                        on_disk_path.display()
                    )),
                    Err(e) => errs.push(format!("missing {}: {e}", on_disk_path.display())),
                }
            }
            let _ = fs::remove_dir_all(&tmp_dir);
            if !errs.is_empty() {
                return Err(errs.join("; "));
            }
            println!(
                "DOCTOR_OK: {} record(s) valid, {} site files byte-exact, 0 external CDNs",
                summary.record_count,
                expected_rels.len()
            );
            Ok(())
        }
    }
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.chars().count() <= max_len {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_len.saturating_sub(1)).collect();
    out.push('~');
    out
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
