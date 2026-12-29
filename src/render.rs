//! Zero-CDN static leaderboard site and 6-SVG chart renderer for `trialproof`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::DEFAULT_SUITE;
use crate::compare::{compute_crystallization_gaps, compute_pareto_frontier};
use crate::schema::{
    EnrichedRecord, EvidenceTier, LeaderboardIndex, SuiteMatrixStatus, TrialproofRecord,
};
use crate::stats::enrich_record;
use crate::suite::{compute_matrix_status, load_launch_matrix};
use crate::validate::validate_record;

/// Summary emitted after `trialproof build-site`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteBuildSummary {
    pub out_dir: PathBuf,
    pub record_count: usize,
    pub pareto_count: usize,
    pub gap_count: usize,
    pub files_written: Vec<PathBuf>,
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn tier_color(tier: EvidenceTier) -> &'static str {
    match tier {
        EvidenceTier::VerifiedReceipt => "#f59e0b",
        EvidenceTier::SealedPaired => "#2dd4bf",
        EvidenceTier::DevScreening => "#60a5fa",
    }
}

fn region_color(region: &str) -> &'static str {
    match region {
        "CN" => "#f59e0b",
        "US" => "#60a5fa",
        "EU" => "#a78bfa",
        _ => "#9ca3af",
    }
}

fn short_model(model: &str) -> String {
    model.rsplit('/').next().unwrap_or(model).to_string()
}

fn short_family(family: &str) -> String {
    family.rsplit('/').next().unwrap_or(family).to_string()
}

fn is_base_variant(er: &EnrichedRecord) -> bool {
    if let Some(ref v) = er.record.model_variant {
        return v.eq_ignore_ascii_case("base");
    }
    let lower = er.record.model.to_ascii_lowercase();
    !(lower.ends_with("-instruct")
        || lower.ends_with("-it")
        || lower.ends_with("-chat")
        || lower.contains("-instruct-")
        || lower.contains("-it-")
        || lower.contains("-chat-"))
}

fn resolve_quant_format<'a>(
    er: &'a EnrichedRecord,
    matrix: Option<&'a SuiteMatrixStatus>,
) -> &'a str {
    if let Some(ref q) = er.record.quant_format {
        return q.as_str();
    }
    if let Some(ms) = matrix
        && let Some(row) = ms
            .rows
            .iter()
            .find(|r| r.spec.model.eq_ignore_ascii_case(&er.record.model))
        && let Some(ref q) = row.spec.quant_format
    {
        return q.as_str();
    }
    "bf16"
}

fn resolve_params_b(er: &EnrichedRecord, matrix: Option<&SuiteMatrixStatus>) -> Option<f64> {
    if let Some(p) = er.record.params_b
        && p.is_finite()
        && p > 0.0
    {
        return Some(p);
    }
    matrix.and_then(|ms| {
        ms.rows
            .iter()
            .find(|r| r.spec.model.eq_ignore_ascii_case(&er.record.model))
            .map(|r| r.spec.params_b)
            .filter(|&p| p.is_finite() && p > 0.0)
    })
}

fn nice_ceil(v: f64, step: f64) -> f64 {
    if v <= 0.0 || !v.is_finite() {
        return step;
    }
    (v / step).ceil() * step
}

fn short_frontier_label(model: &str, delta_pts: f64) -> String {
    let name = short_model(model)
        .replace("-Instruct-2512", "-Inst")
        .replace("-Instruct-2509", "-Inst")
        .replace("-instruct", "-inst")
        .replace("-1025-", "-")
        .replace("Inkling-2-Mini-Base", "Inkling-2-Mini-B");
    format!("{name} {delta_pts:+.1}")
}

fn estimate_text_box(
    tx: f64,
    ty: f64,
    anchor: &str,
    text: &str,
    font_size: f64,
) -> (f64, f64, f64, f64) {
    let w = text.chars().count() as f64 * font_size * 0.59 + 2.0;
    let h = font_size * 1.18;
    let (x0, x1) = match anchor {
        "end" => (tx - w, tx),
        "middle" => (tx - w / 2.0, tx + w / 2.0),
        _ => (tx, tx + w),
    };
    let y0 = ty - h * 0.82;
    let y1 = ty + h * 0.18;
    (x0, y0, x1, y1)
}

fn rects_overlap_area(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64), pad: f64) -> f64 {
    let ox = ((a.2 + pad).min(b.2 + pad) - (a.0 - pad).max(b.0 - pad)).max(0.0);
    let oy = ((a.3 + pad).min(b.3 + pad) - (a.1 - pad).max(b.1 - pad)).max(0.0);
    ox * oy
}

fn clamp_label_into_bounds(
    tx: f64,
    ty: f64,
    anchor: &str,
    text: &str,
    font_size: f64,
    bounds: (f64, f64, f64, f64),
) -> (f64, f64, (f64, f64, f64, f64)) {
    let mut rect = estimate_text_box(tx, ty, anchor, text, font_size);
    let mut shift_x = 0.0_f64;
    let mut shift_y = 0.0_f64;
    if rect.0 < bounds.0 {
        shift_x += bounds.0 - rect.0;
    } else if rect.2 > bounds.2 {
        shift_x -= rect.2 - bounds.2;
    }
    if rect.1 < bounds.1 {
        shift_y += bounds.1 - rect.1;
    } else if rect.3 > bounds.3 {
        shift_y -= rect.3 - bounds.3;
    }
    rect = (
        rect.0 + shift_x,
        rect.1 + shift_y,
        rect.2 + shift_x,
        rect.3 + shift_y,
    );
    (tx + shift_x, ty + shift_y, rect)
}

struct PlacedLabel {
    tx: f64,
    ty: f64,
    anchor: &'static str,
    rect: (f64, f64, f64, f64),
    nx: f64,
    ny: f64,
    edge_dist: f64,
}

struct LabelContext<'a> {
    bounds: (f64, f64, f64, f64),
    obstacles: &'a [(f64, f64, f64, f64)],
    dot_obstacles: &'a [(f64, f64, f64, f64)],
}

fn place_label_collision_free(
    cx: f64,
    cy: f64,
    base_r: f64,
    text: &str,
    font_size: f64,
    ctx: &LabelContext<'_>,
) -> PlacedLabel {
    let bounds = ctx.bounds;
    let obstacles = ctx.obstacles;
    let dot_obstacles = ctx.dot_obstacles;
    // 16 angles around the full circle, starting with cardinal/diagonal slots.
    const ANGLES_DEG: [f64; 16] = [
        0.0, 180.0, -90.0, 90.0, -45.0, -135.0, 45.0, 135.0, -22.5, -157.5, 22.5, 157.5, -67.5,
        -112.5, 67.5, 112.5,
    ];
    const RAD_MULTS: [f64; 9] = [1.0, 1.8, 2.6, 3.6, 4.8, 6.2, 7.8, 9.6, 12.0];
    let pad = 1.6_f64;

    let score_candidate = |tx: f64, ty: f64, anchor: &'static str| -> (f64, PlacedLabel) {
        let (ctx, cty, rect) = clamp_label_into_bounds(tx, ty, anchor, text, font_size, bounds);
        let nx = cx.clamp(rect.0, rect.2);
        let ny = cy.clamp(rect.1, rect.3);
        let edge_dist = (nx - cx).hypot(ny - cy);
        let mut penalty = edge_dist * 0.15;
        // Slight penalty for heavy clamping movement.
        penalty += (ctx - tx).hypot(cty - ty) * 0.5;
        for &ob in obstacles {
            let area = rects_overlap_area(rect, ob, pad);
            if area > 0.0 {
                penalty += 10_000.0 + area * 10.0;
            }
        }
        for &db in dot_obstacles {
            let area = rects_overlap_area(rect, db, 1.0);
            if area > 0.0 {
                penalty += 2_000.0 + area * 5.0;
            }
        }
        (
            penalty,
            PlacedLabel {
                tx: ctx,
                ty: cty,
                anchor,
                rect,
                nx,
                ny,
                edge_dist,
            },
        )
    };

    let mut best_score = f64::INFINITY;
    let mut best: Option<PlacedLabel> = None;

    for mult in RAD_MULTS {
        let rad = base_r * mult;
        for deg in ANGLES_DEG {
            let theta = deg.to_radians();
            let dx = rad * theta.cos() * if mult > 1.0 { 1.15 } else { 1.0 };
            let dy = rad * theta.sin();
            let anchor: &'static str = if theta.cos() > 0.25 {
                "start"
            } else if theta.cos() < -0.25 {
                "end"
            } else {
                "middle"
            };
            let ty = if anchor == "middle" {
                cy + dy + if dy < 0.0 { -1.0 } else { font_size * 0.85 }
            } else {
                cy + dy + font_size * 0.32
            };
            let tx = cx + dx;
            let (score, cand) = score_candidate(tx, ty, anchor);
            if score < best_score {
                if score < 1_000.0 && mult <= 1.0 {
                    return cand;
                }
                best_score = score;
                best = Some(cand);
            }
        }
        if best_score < 1_000.0 {
            return best.expect("best set");
        }
    }

    // Deterministic plot-wide fallback grid scan if dense rings still collide.
    let w = estimate_text_box(0.0, 0.0, "start", text, font_size).2;
    let step_x = 18.0_f64;
    let step_y = 13.0_f64;
    let mut gy = bounds.1 + font_size;
    while gy <= bounds.3 - 2.0 {
        let mut gx = bounds.0;
        while gx + w <= bounds.2 {
            let (score, cand) = score_candidate(gx, gy, "start");
            if score < best_score {
                best_score = score;
                best = Some(cand);
                if score < 1_000.0 {
                    break;
                }
            }
            gx += step_x;
        }
        gy += step_y;
    }
    best.expect("at least one label candidate evaluated")
}

/// 1. Standalone SVG: TV Drift (x) vs Paired Gain pts (y) with iso-malleability rays,
///    Pareto frontier, and CN/US/EU region tags.
pub fn render_malleability_svg(records: &[EnrichedRecord]) -> String {
    let width = 880.0_f64;
    let height = 430.0_f64;
    let pad_l = 74.0_f64;
    let pad_r = 36.0_f64;
    let pad_t = 58.0_f64;
    let pad_b = 62.0_f64;
    let plot_w = width - pad_l - pad_r;
    let plot_h = height - pad_t - pad_b;

    let plotted: Vec<&EnrichedRecord> = records
        .iter()
        .filter(|r| matches!(r.record.tv_vs_base, Some(tv) if tv.is_finite() && tv >= 0.0))
        .collect();

    let max_tv_raw = plotted
        .iter()
        .filter_map(|r| r.record.tv_vs_base)
        .fold(0.08_f64, f64::max);
    let max_gain_raw = plotted
        .iter()
        .map(|r| r.record.delta_pts)
        .fold(10.0_f64, f64::max);
    let min_gain_raw = plotted
        .iter()
        .map(|r| r.record.delta_pts)
        .fold(0.0_f64, f64::min);

    let x_max = nice_ceil(max_tv_raw * 1.18, 0.02);
    let y_max = nice_ceil(max_gain_raw * 1.18, 2.0);
    let y_min = if min_gain_raw < 0.0 {
        -nice_ceil(-min_gain_raw * 1.15, 2.0)
    } else {
        0.0
    };

    let sx = |tv: f64| pad_l + (tv / x_max) * plot_w;
    let sy = |gain: f64| pad_t + plot_h - ((gain - y_min) / (y_max - y_min)) * plot_h;

    let mut s = String::with_capacity(12288);
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="Malleability Frontier: TV Drift vs Paired Gain">"#
    );
    s.push_str(
        r##"<defs>
  <linearGradient id="bgGrad" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#0d1117"/>
    <stop offset="100%" stop-color="#111827"/>
  </linearGradient>
</defs>
<rect width="100%" height="100%" rx="12" fill="url(#bgGrad)" stroke="#243041" stroke-width="1"/>
"##,
    );
    let _ = writeln!(
        s,
        r##"<text x="{pad_l}" y="29" fill="#f3f4f6" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="16" font-weight="700">Malleability Frontier — Paired Gain vs. TV Drift (256 TPL-1 / 512 SQL Anchors)</text>"##
    );
    let _ = writeln!(
        s,
        r##"<text x="{pad_l}" y="46" fill="#9ca3af" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11">Upper-left is best: large verified accuracy gains per unit of distributional drift (iso-malleability rays in pts/TV)</text>"##
    );

    for i in 0..=4 {
        let tv = x_max * (i as f64 / 4.0);
        let x = sx(tv);
        let _ = writeln!(
            s,
            r##"<line x1="{x:.1}" y1="{pad_t:.1}" x2="{x:.1}" y2="{:.1}" stroke="#1f2937" stroke-width="1"/>"##,
            pad_t + plot_h
        );
        let _ = writeln!(
            s,
            r##"<text x="{x:.1}" y="{:.1}" fill="#9ca3af" text-anchor="middle" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10">{tv:.3}</text>"##,
            pad_t + plot_h + 18.0
        );
    }
    for i in 0..=4 {
        let gain = y_min + (y_max - y_min) * (i as f64 / 4.0);
        let y = sy(gain);
        let _ = writeln!(
            s,
            r##"<line x1="{pad_l:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="#1f2937" stroke-width="1"/>"##,
            pad_l + plot_w
        );
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="{:.1}" fill="#9ca3af" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10">{gain:+.0}</text>"##,
            pad_l - 10.0,
            y + 3.5
        );
    }

    let mut label_obstacles: Vec<(f64, f64, f64, f64)> = Vec::new();
    for slope in [50.0_f64, 100.0, 200.0] {
        let end_tv = (y_max / slope).min(x_max);
        let end_gain = end_tv * slope;
        let rx = (sx(end_tv) - 4.0).max(pad_l + 48.0);
        let ry = (sy(end_gain) + 11.0).min(pad_t + plot_h - 6.0);
        let ray_txt = format!("{slope:.0} pts/TV");
        label_obstacles.push(estimate_text_box(rx, ry, "end", &ray_txt, 9.5));
        let _ = writeln!(
            s,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#374151" stroke-dasharray="4 5" stroke-width="1"/>"##,
            sx(0.0),
            sy(0.0),
            sx(end_tv),
            sy(end_gain)
        );
        let _ = writeln!(
            s,
            r##"<text x="{rx:.1}" y="{ry:.1}" fill="#6b7280" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5">{ray_txt}</text>"##
        );
    }

    let mut frontier: Vec<&EnrichedRecord> = plotted
        .iter()
        .copied()
        .filter(|r| r.on_pareto_frontier)
        .collect();
    frontier.sort_by(|a, b| {
        a.record
            .tv_vs_base
            .unwrap_or(0.0)
            .total_cmp(&b.record.tv_vs_base.unwrap_or(0.0))
    });
    if frontier.len() >= 2 {
        let pts: Vec<String> = frontier
            .iter()
            .map(|r| {
                format!(
                    "{:.1},{:.1}",
                    sx(r.record.tv_vs_base.unwrap_or(0.0)),
                    sy(r.record.delta_pts)
                )
            })
            .collect();
        let _ = writeln!(
            s,
            r##"<polyline fill="none" stroke="#f59e0b" stroke-opacity="0.55" stroke-width="2" stroke-dasharray="6 4" points="{}"/>"##,
            pts.join(" ")
        );
    }

    let _ = writeln!(
        s,
        r##"<text x="{:.1}" y="{:.1}" fill="#d1d5db" text-anchor="middle" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11.5" font-weight="600">Mean Total-Variation Drift vs. Base (TV; 256 TPL-1 / 512 SQL anchors)</text>"##,
        pad_l + plot_w / 2.0,
        height - 18.0
    );
    let _ = writeln!(
        s,
        r##"<text x="22" y="{:.1}" fill="#d1d5db" text-anchor="middle" transform="rotate(-90 22 {:.1})" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11.5" font-weight="600">Paired Gain (percentage points)</text>"##,
        pad_t + plot_h / 2.0,
        pad_t + plot_h / 2.0
    );

    // Precompute geometry & dot obstacle boxes so labels never cover any plotted dot.
    struct FrontierDot<'a> {
        er: &'a EnrichedRecord,
        tv: f64,
        cx: f64,
        cy: f64,
        r: f64,
        short_lbl: String,
        title: String,
    }
    let mut dots: Vec<FrontierDot<'_>> = plotted
        .iter()
        .map(|er| {
            let tv = er.record.tv_vs_base.unwrap_or(0.0);
            let gain = er.record.delta_pts;
            let cx = sx(tv);
            let cy = sy(gain);
            let r = ((er.record.n as f64).sqrt() / 5.5).clamp(6.0, 12.5);
            let reg = er.record.region.as_deref().unwrap_or("--");
            let title = format!(
                "[{}] {} ({}, {:+.2} pts): TV={tv:.4}, gain={:+.2} pts, grade={}, n={}",
                reg,
                short_model(&er.record.model),
                er.record.split,
                gain,
                gain,
                er.malleability_grade,
                er.record.n
            );
            FrontierDot {
                er,
                tv,
                cx,
                cy,
                r,
                short_lbl: short_frontier_label(&er.record.model, gain),
                title,
            }
        })
        .collect();

    let dot_obstacles: Vec<(f64, f64, f64, f64)> = dots
        .iter()
        .map(|d| {
            (
                d.cx - d.r - 2.0,
                d.cy - d.r - 2.0,
                d.cx + d.r + 2.0,
                d.cy + d.r + 2.0,
            )
        })
        .collect();

    // Place Pareto frontier and high-magnitude points first so key labels stay close.
    dots.sort_by(|a, b| {
        b.er.on_pareto_frontier
            .cmp(&a.er.on_pareto_frontier)
            .then_with(|| {
                b.er.record
                    .delta_pts
                    .abs()
                    .total_cmp(&a.er.record.delta_pts.abs())
            })
            .then_with(|| a.tv.total_cmp(&b.tv))
            .then_with(|| a.er.record.model.cmp(&b.er.record.model))
    });

    let bounds = (
        pad_l + 2.0,
        pad_t + 2.0,
        pad_l + plot_w - 2.0,
        pad_t + plot_h - 2.0,
    );
    let label_fs = 8.8_f64;
    let mut leaders_svg = String::new();
    let mut labels_svg = String::new();
    let mut circles_svg = String::new();

    for d in &dots {
        let color = tier_color(d.er.tier);
        let ring = if d.er.on_pareto_frontier {
            r##"stroke="#fef3c7" stroke-width="2""##
        } else {
            r##"stroke="#0d1117" stroke-width="1.5""##
        };
        let _ = writeln!(
            circles_svg,
            r##"<g><title>{}</title><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{color}" fill-opacity="0.88" {ring}/></g>"##,
            xml_escape(&d.title),
            d.cx,
            d.cy,
            d.r
        );
        let base_r = d.r + 7.0;
        let placed = place_label_collision_free(
            d.cx,
            d.cy,
            base_r,
            &d.short_lbl,
            label_fs,
            &LabelContext {
                bounds,
                obstacles: &label_obstacles,
                dot_obstacles: &dot_obstacles,
            },
        );
        label_obstacles.push(placed.rect);
        if placed.edge_dist > 1.4 * base_r {
            let vx = placed.nx - d.cx;
            let vy = placed.ny - d.cy;
            let vlen = vx.hypot(vy);
            if vlen > d.r + 2.0 {
                let lx0 = d.cx + (vx / vlen) * (d.r + 1.5);
                let ly0 = d.cy + (vy / vlen) * (d.r + 1.5);
                let _ = writeln!(
                    leaders_svg,
                    r##"<line x1="{lx0:.1}" y1="{ly0:.1}" x2="{:.1}" y2="{:.1}" stroke="#4b5563" stroke-opacity="0.72" stroke-width="0.9"/>"##,
                    placed.nx, placed.ny
                );
            }
        }
        let fill = if d.er.on_pareto_frontier {
            "#fef3c7"
        } else {
            "#e5e7eb"
        };
        let _ = writeln!(
            labels_svg,
            r##"<text class="pt-label" x="{:.1}" y="{:.1}" fill="{fill}" text-anchor="{}" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="{label_fs:.1}" font-weight="600">{}</text>"##,
            placed.tx,
            placed.ty,
            placed.anchor,
            xml_escape(&d.short_lbl)
        );
    }

    s.push_str(&leaders_svg);
    s.push_str(&circles_svg);
    s.push_str(&labels_svg);

    let lx = pad_l + plot_w - 308.0;
    let ly = 26.0;
    for (idx, (color, name)) in [
        ("#f59e0b", "Verified Receipt"),
        ("#2dd4bf", "Sealed Paired"),
        ("#60a5fa", "Dev Screening"),
    ]
    .iter()
    .enumerate()
    {
        let ox = lx + idx as f64 * 108.0;
        let _ = writeln!(
            s,
            r##"<circle cx="{ox:.1}" cy="{:.1}" r="4.5" fill="{color}"/><text x="{:.1}" y="{:.1}" fill="#d1d5db" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="10">{name}</text>"##,
            ly - 3.0,
            ox + 9.0,
            ly + 0.5
        );
    }
    s.push_str("</svg>\n");
    s
}

/// 2. Standalone SVG: Paired Base -> Post-RL accuracy dumbbell chart with 95% Wilson CIs.
pub fn render_gain_ladder_svg(records: &[EnrichedRecord]) -> String {
    let width = 880.0_f64;
    let row_h = 56.0_f64;
    let pad_l = 250.0_f64;
    let pad_r = 98.0_f64;
    let pad_t = 68.0_f64;
    let pad_b = 48.0_f64;
    let rows = records.len().max(1) as f64;
    let height = pad_t + rows * row_h + pad_b;
    let plot_w = width - pad_l - pad_r;

    let min_acc = records
        .iter()
        .map(|r| r.base_ci95[0].min(r.cand_ci95[0]))
        .fold(0.35_f64, f64::min);
    let max_acc = records
        .iter()
        .map(|r| {
            let mut m = r.base_ci95[1].max(r.cand_ci95[1]);
            if let Some(ref rm) = r.record.reference_model {
                m = m.max(rm.accuracy);
            }
            m
        })
        .fold(0.75_f64, f64::max);

    let x_min = ((min_acc - 0.04).max(0.0) * 20.0).floor() / 20.0;
    let x_max = ((max_acc + 0.04).min(1.0) * 20.0).ceil() / 20.0;
    let span = (x_max - x_min).max(0.1);
    let sx = |acc: f64| pad_l + ((acc - x_min) / span) * plot_w;

    let mut s = String::with_capacity(8192);
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="Paired Accuracy Gain Ladder">"#
    );
    s.push_str(
        r##"<defs>
  <linearGradient id="ladderBg" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#0d1117"/>
    <stop offset="100%" stop-color="#111827"/>
  </linearGradient>
</defs>
<rect width="100%" height="100%" rx="12" fill="url(#ladderBg)" stroke="#243041" stroke-width="1"/>
"##,
    );
    let _ = writeln!(
        s,
        r##"<text x="28" y="30" fill="#f3f4f6" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="16" font-weight="700">Paired Base -> Post-RL Accuracy Ladder (95% Wilson CI)</text>"##
    );
    let _ = writeln!(
        s,
        r##"<text x="28" y="48" fill="#9ca3af" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11">Hollow circle = Pre-RL Base · Filled circle = Post-RL Refined · Diamond = larger untrained reference model</text>"##
    );

    for i in 0..=4 {
        let acc = x_min + span * (i as f64 / 4.0);
        let x = sx(acc);
        let _ = writeln!(
            s,
            r##"<line x1="{x:.1}" y1="{pad_t:.1}" x2="{x:.1}" y2="{:.1}" stroke="#1f2937" stroke-width="1"/>"##,
            pad_t + rows * row_h
        );
        let _ = writeln!(
            s,
            r##"<text x="{x:.1}" y="{:.1}" fill="#9ca3af" text-anchor="middle" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10">{:.0}%</text>"##,
            pad_t + rows * row_h + 20.0,
            acc * 100.0
        );
    }

    for (idx, er) in records.iter().enumerate() {
        let cy = pad_t + idx as f64 * row_h + row_h / 2.0;
        let color = tier_color(er.tier);
        let x_base = sx(er.record.base_accuracy);
        let x_cand = sx(er.record.cand_accuracy);
        let title = format!("{} · {}", short_model(&er.record.model), er.record.task);
        let subtitle = format!(
            "{} · n={} · Grade {}",
            er.record.split, er.record.n, er.malleability_grade
        );

        if idx > 0 {
            let y_sep = pad_t + idx as f64 * row_h;
            let _ = writeln!(
                s,
                r##"<line x1="24" y1="{y_sep:.1}" x2="{:.1}" y2="{y_sep:.1}" stroke="#1a2230" stroke-width="1"/>"##,
                width - 24.0
            );
        }
        let _ = writeln!(
            s,
            r##"<text x="28" y="{:.1}" fill="#f3f4f6" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="12" font-weight="600">{}</text>"##,
            cy - 3.0,
            xml_escape(&title)
        );
        let _ = writeln!(
            s,
            r##"<text x="28" y="{:.1}" fill="#9ca3af" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10">{}</text>"##,
            cy + 12.0,
            xml_escape(&subtitle)
        );
        let _ = writeln!(
            s,
            r##"<line x1="{:.1}" y1="{cy:.1}" x2="{:.1}" y2="{cy:.1}" stroke="#6b7280" stroke-width="1.5" stroke-opacity="0.7"/>"##,
            sx(er.base_ci95[0]),
            sx(er.base_ci95[1])
        );
        let _ = writeln!(
            s,
            r##"<line x1="{:.1}" y1="{cy:.1}" x2="{:.1}" y2="{cy:.1}" stroke="{color}" stroke-width="2" stroke-opacity="0.6"/>"##,
            sx(er.cand_ci95[0]),
            sx(er.cand_ci95[1])
        );
        let _ = writeln!(
            s,
            r##"<line x1="{x_base:.1}" y1="{cy:.1}" x2="{x_cand:.1}" y2="{cy:.1}" stroke="{color}" stroke-width="4" stroke-linecap="round"/>"##
        );
        let _ = writeln!(
            s,
            r##"<circle cx="{x_base:.1}" cy="{cy:.1}" r="5.5" fill="#0d1117" stroke="#9ca3af" stroke-width="2"/>"##
        );
        let _ = writeln!(
            s,
            r##"<circle cx="{x_cand:.1}" cy="{cy:.1}" r="6.5" fill="{color}" stroke="#0d1117" stroke-width="1.5"/>"##
        );
        if let Some(ref rm) = er.record.reference_model {
            let xr = sx(rm.accuracy);
            let _ = writeln!(
                s,
                r##"<polygon points="{xr:.1},{:.1} {:.1},{cy:.1} {xr:.1},{:.1} {:.1},{cy:.1}" fill="#e5e7eb" stroke="#0d1117" stroke-width="1"><title>{}: {:.2}%</title></polygon>"##,
                cy - 6.0,
                xr + 6.0,
                cy + 6.0,
                xr - 6.0,
                xml_escape(&rm.model),
                rm.accuracy * 100.0
            );
        }
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="{:.1}" fill="{color}" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="11.5" font-weight="700">{:+.2} pts</text>"##,
            width - 26.0,
            cy + 4.0,
            er.record.delta_pts
        );
    }
    s.push_str("</svg>\n");
    s
}

/// 3. Standalone SVG: CN vs US vs EU Tier 1 & Tier 2 Launch Matrix coverage card.
pub fn render_region_matrix_svg(matrix: Option<&SuiteMatrixStatus>) -> String {
    let max_rows = matrix
        .map(|ms| {
            ["CN", "US", "EU"]
                .iter()
                .map(|c| ms.rows.iter().filter(|r| r.spec.region == *c).count())
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(7);
    let col_h = (46.0 + max_rows as f64 * 29.0).max(248.0);
    let width = 880.0_f64;
    let height = 68.0 + col_h + 24.0;
    let mut s = String::with_capacity(8192);
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="Three-Tier CN US EU Launch Matrix">"#
    );
    s.push_str(
        r##"<defs>
  <linearGradient id="matBg" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#0d1117"/>
    <stop offset="100%" stop-color="#111827"/>
  </linearGradient>
</defs>
<rect width="100%" height="100%" rx="12" fill="url(#matBg)" stroke="#243041" stroke-width="1"/>
<text x="28" y="30" fill="#f3f4f6" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="16" font-weight="700">Three-Tier Global Launch Matrix (CN · US · EU — Apache-2.0 / MIT)</text>
<text x="28" y="48" fill="#9ca3af" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11">Tier 1 (0.6B–4B, L4) · Tier 2 (7B–12B, A100-40) · Tier 3 (20B–26B, A100-80) · Gold = Verified · Teal = Sealed · Dashed = Queued</text>
"##,
    );

    let Some(ms) = matrix else {
        s.push_str(
            r##"<text x="440" y="180" fill="#9ca3af" text-anchor="middle" font-family="ui-sans-serif,system-ui,sans-serif" font-size="13">No launch matrix loaded (pass --suite suites/suite-v1-launch.json)</text></svg>"##,
        );
        return s;
    };

    let cols = [
        ("CN", "China · Alibaba Qwen", 28.0_f64),
        (
            "US",
            "United States · Google / MS / HF / TML / OpenAI",
            312.0_f64,
        ),
        ("EU", "Europe · Mistral AI / Swiss AI", 596.0_f64),
    ];
    let col_w = 256.0_f64;

    for (code, title, x) in cols {
        let rc = region_color(code);
        let _ = writeln!(
            s,
            r##"<rect x="{x:.1}" y="68" width="{col_w:.1}" height="{col_h:.1}" rx="10" fill="#0b0f17" stroke="#233044" stroke-width="1"/>"##
        );
        let _ = writeln!(
            s,
            r##"<rect x="{x:.1}" y="68" width="{col_w:.1}" height="3" rx="1.5" fill="{rc}"/>"##
        );
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="90" fill="{rc}" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="11" font-weight="700">{code}</text>"##,
            x + 12.0
        );
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="90" fill="#9ca3af" font-family="ui-sans-serif,system-ui,sans-serif" font-size="9.5">{}</text>"##,
            x + 34.0,
            xml_escape(title)
        );

        let mut y = 104.0_f64;
        for row in ms.rows.iter().filter(|r| r.spec.region == code) {
            let (fill, stroke, dash, dot) = match row.status.as_str() {
                "verified_receipt" => ("rgba(245,158,11,0.14)", "#f59e0b", "", "#f59e0b"),
                "sealed_paired" => ("rgba(45,212,191,0.12)", "#2dd4bf", "", "#2dd4bf"),
                "dev_screening" => ("rgba(96,165,250,0.12)", "#60a5fa", "", "#60a5fa"),
                _ => ("#101622", "#2b374b", r#"stroke-dasharray="3 3""#, "#4b5563"),
            };
            let _ = writeln!(
                s,
                r##"<rect x="{:.1}" y="{y:.1}" width="{:.1}" height="24" rx="5" fill="{fill}" stroke="{stroke}" stroke-width="1" {dash}/>"##,
                x + 10.0,
                col_w - 20.0
            );
            let _ = writeln!(
                s,
                r##"<circle cx="{:.1}" cy="{:.1}" r="3.5" fill="{dot}"/>"##,
                x + 21.0,
                y + 12.0
            );
            let name = short_model(&row.spec.model);
            let tier_tag = if row.spec.tier_class.starts_with("tier1") {
                "T1"
            } else if row.spec.tier_class.starts_with("tier2") {
                "T2"
            } else {
                "T3"
            };
            let _ = writeln!(
                s,
                r##"<text x="{:.1}" y="{:.1}" fill="#e5e7eb" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5">{}</text>"##,
                x + 30.0,
                y + 15.5,
                xml_escape(&name)
            );
            let _ = writeln!(
                s,
                r##"<text x="{:.1}" y="{:.1}" fill="#9ca3af" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9">{tier_tag} · {:.1}B</text>"##,
                x + col_w - 16.0,
                y + 15.5,
                row.spec.params_b
            );
            y += 29.0;
        }
    }
    s.push_str("</svg>\n");
    s
}

/// 4. Standalone SVG: 3-Round Compounding Trajectory & Crystallization/Headroom preview.
pub fn render_crystallization_headroom_svg(records: &[EnrichedRecord]) -> String {
    let width = 880.0_f64;
    let height = 334.0_f64;
    let mut s = String::with_capacity(12288);
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="Compounding Curve and Crystallization Readiness">"#
    );
    s.push_str(
        r##"<defs>
  <linearGradient id="chBg" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#0d1117"/>
    <stop offset="100%" stop-color="#111827"/>
  </linearGradient>
</defs>
<rect width="100%" height="100%" rx="12" fill="url(#chBg)" stroke="#243041" stroke-width="1"/>
<text x="28" y="29" fill="#f3f4f6" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="16" font-weight="700">Compounding Trajectory &amp; Crystallization Gap Pairs</text>
"##,
    );

    // Left panel: real compounding curve(s).
    s.push_str(
        r##"<rect x="28" y="48" width="430" height="262" rx="9" fill="#0b0f17" stroke="#223044" stroke-width="1"/>
<text x="44" y="69" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="12" font-weight="600">Multi-Round Compounding Curve (TV Drift vs. Gain)</text>
"##,
    );
    if let Some(er) = records.iter().find(|r| {
        r.record
            .compounding_curve
            .as_ref()
            .is_some_and(|c| !c.is_empty())
    }) {
        let curve = er.record.compounding_curve.as_ref().expect("checked");
        let max_tv = curve
            .iter()
            .filter_map(|p| p.tv_vs_base)
            .fold(0.08_f64, f64::max)
            * 1.15;
        let max_d = curve.iter().map(|p| p.delta_pts).fold(16.0_f64, f64::max) * 1.15;
        let px0 = 66.0_f64;
        let py0 = 92.0_f64;
        let pw = 368.0_f64;
        let ph = 180.0_f64;
        let sx = |tv: f64| px0 + (tv / max_tv) * pw;
        let sy = |d: f64| py0 + ph - (d / max_d) * ph;

        let mut pts = vec![format!("{:.1},{:.1}", sx(0.0), sy(0.0))];
        for pt in curve {
            if let Some(tv) = pt.tv_vs_base {
                pts.push(format!("{:.1},{:.1}", sx(tv), sy(pt.delta_pts)));
            }
        }
        let _ = writeln!(
            s,
            r##"<line x1="{px0:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#273449" stroke-width="1"/>"##,
            py0 + ph,
            px0 + pw,
            py0 + ph
        );
        let _ = writeln!(
            s,
            r##"<line x1="{px0:.1}" y1="{py0:.1}" x2="{px0:.1}" y2="{:.1}" stroke="#273449" stroke-width="1"/>"##,
            py0 + ph
        );
        let _ = writeln!(
            s,
            r##"<polyline fill="none" stroke="#2dd4bf" stroke-width="2.5" points="{}"/>"##,
            pts.join(" ")
        );
        for pt in curve {
            if let Some(tv) = pt.tv_vs_base {
                let cx = sx(tv);
                let cy = sy(pt.delta_pts);
                let _ = writeln!(
                    s,
                    r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="5" fill="#2dd4bf" stroke="#0b0f17" stroke-width="1.5"/>"##
                );
                let _ = writeln!(
                    s,
                    r##"<text x="{cx:.1}" y="{:.1}" fill="#e5e7eb" text-anchor="middle" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5">R{} {:+.1}</text>"##,
                    (cy - 10.0).max(py0 + 9.0),
                    pt.round,
                    pt.delta_pts
                );
            }
        }
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="295" fill="#9ca3af" text-anchor="middle" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5">{} · real 3-round TV drift trajectory</text>"##,
            px0 + pw / 2.0,
            xml_escape(&short_model(&er.record.model))
        );
    }

    // Right panel: all 7 Option B Base-vs-Instruct Crystallization Gap pairs with live badges.
    let gaps = compute_crystallization_gaps(records);
    let mut gap_by_family = std::collections::HashMap::new();
    for g in &gaps {
        let key = g.model_family.to_ascii_lowercase();
        gap_by_family
            .entry(key)
            .or_insert(g.crystallization_gap * 100.0);
    }
    s.push_str(
        r##"<rect x="478" y="48" width="374" height="262" rx="9" fill="#0b0f17" stroke="#223044" stroke-width="1"/>
<text x="496" y="69" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="12" font-weight="600">Base-vs-Instruct Crystallization Pairs (7 Pairs)</text>
<text x="496" y="86" fill="#9ca3af" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">Gap = ERR(Base) - ERR(Instruct) — measures RL freezing</text>
"##,
    );
    let pairs = [
        (
            "CN",
            "qwen/qwen3.5-4b",
            "Qwen3.5-4B (Base vs Inst)",
            "Tier 1 · L4",
            "#f59e0b",
        ),
        (
            "US",
            "google/gemma-4-e4b",
            "Gemma 4 E4B (Base vs it)",
            "Tier 1 · L4",
            "#60a5fa",
        ),
        (
            "US",
            "huggingfacetb/smollm3-3b",
            "SmolLM3-3B (Base vs Inst)",
            "Tier 1 · L4",
            "#60a5fa",
        ),
        (
            "US",
            "thinkingmachines/inkling-2-mini",
            "Inkling-2-Mini (Base vs Inst)",
            "Tier 3 · A100",
            "#60a5fa",
        ),
        (
            "US",
            "google/gemma-4-12b",
            "Gemma 4 12B (Base vs it)",
            "Tier 2 · A100",
            "#60a5fa",
        ),
        (
            "EU",
            "swiss-ai/apertus-8b-2509",
            "Apertus-8B (Base vs Inst)",
            "Tier 2 · A100",
            "#a78bfa",
        ),
        (
            "CN",
            "qwen/qwen3.5-9b",
            "Qwen3.5-9B (Base vs Inst)",
            "Tier 2 · A100",
            "#f59e0b",
        ),
    ];
    for (idx, (reg, family_key, label, tier, color)) in pairs.iter().enumerate() {
        let y = 98.0 + idx as f64 * 30.0;
        let measured = gap_by_family.get(*family_key).copied();
        let border = if measured.is_some() {
            "#1f4b44"
        } else {
            "#263347"
        };
        let _ = writeln!(
            s,
            r##"<rect x="496" y="{y:.1}" width="338" height="25" rx="5" fill="#101622" stroke="{border}" stroke-width="1"/>"##
        );
        let _ = writeln!(
            s,
            r##"<text x="506" y="{:.1}" fill="{color}" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5" font-weight="700">{reg}</text>"##,
            y + 16.0
        );
        let _ = writeln!(
            s,
            r##"<text x="530" y="{:.1}" fill="#e5e7eb" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10.2">{label}</text>"##,
            y + 16.0
        );
        if let Some(gap_pct) = measured {
            let gap_color = if gap_pct > 5.0 {
                "#f87171"
            } else if gap_pct < -5.0 {
                "#2dd4bf"
            } else {
                "#f59e0b"
            };
            let gap_txt = if gap_pct.abs() < 0.05 {
                "Gap 0.0%".to_string()
            } else {
                format!("Gap {gap_pct:+.1}%")
            };
            let _ = writeln!(
                s,
                r##"<text x="824" y="{:.1}" fill="{gap_color}" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.2" font-weight="700">{gap_txt}</text>"##,
                y + 16.0
            );
        } else {
            let _ = writeln!(
                s,
                r##"<text x="824" y="{:.1}" fill="#9ca3af" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9">{tier}</text>"##,
                y + 16.0
            );
        }
    }

    s.push_str("</svg>\n");
    s
}

/// 5. Standalone SVG: Parameter scaling curve (log-scale 0.5B–30B vs ERR%) on
///    `tpl1_novel_dsl` (`standard-v1`), connecting same-family ladders and
///    distinguishing dense `bf16` circles from pre-quantized diamond markers.
pub fn render_scaling_curve_svg(
    records: &[EnrichedRecord],
    matrix: Option<&SuiteMatrixStatus>,
) -> String {
    let width = 880.0_f64;
    let height = 430.0_f64;
    let pad_l = 74.0_f64;
    let pad_r = 40.0_f64;
    let pad_t = 76.0_f64;
    let pad_b = 62.0_f64;
    let plot_w = width - pad_l - pad_r;
    let plot_h = height - pad_t - pad_b;

    struct ScalingPoint<'a> {
        er: &'a EnrichedRecord,
        params_b: f64,
        err_pct: f64,
        quant: &'a str,
        is_base: bool,
        cx: f64,
        cy: f64,
    }

    let mut raw: Vec<(&EnrichedRecord, f64, f64, &str, bool)> = records
        .iter()
        .filter(|r| {
            r.record.task == "tpl1_novel_dsl" && r.record.track.as_deref() == Some("standard-v1")
        })
        .filter_map(|r| {
            let p = resolve_params_b(r, matrix)?;
            let err_pct = r.record.error_reduction_ratio * 100.0;
            if !err_pct.is_finite() {
                return None;
            }
            let quant = resolve_quant_format(r, matrix);
            Some((r, p, err_pct, quant, is_base_variant(r)))
        })
        .collect();

    raw.sort_by(|a, b| {
        a.1.total_cmp(&b.1)
            .then_with(|| b.2.total_cmp(&a.2))
            .then_with(|| a.0.record.model.cmp(&b.0.record.model))
    });

    let x_min_b = 0.5_f64;
    let x_max_b = 30.0_f64;
    let ln_min = x_min_b.ln();
    let ln_span = x_max_b.ln() - ln_min;
    let sx = |p: f64| pad_l + ((p.clamp(x_min_b, x_max_b).ln() - ln_min) / ln_span) * plot_w;

    let min_err = raw.iter().map(|t| t.2).fold(-25.0_f64, f64::min);
    let max_err = raw.iter().map(|t| t.2).fold(100.0_f64, f64::max);
    let y_min = ((min_err - 8.0) / 25.0).floor() * 25.0;
    let y_max = ((max_err + 10.0) / 25.0).ceil() * 25.0;
    let y_span = (y_max - y_min).max(50.0);
    let sy = |e: f64| pad_t + plot_h - ((e - y_min) / y_span) * plot_h;

    let mut points: Vec<ScalingPoint<'_>> = raw
        .into_iter()
        .map(|(er, params_b, err_pct, quant, is_base)| ScalingPoint {
            er,
            params_b,
            err_pct,
            quant,
            is_base,
            cx: sx(params_b),
            cy: sy(err_pct),
        })
        .collect();

    // Deterministic slight horizontal jitter only when markers overlap closely.
    let mut placed_pts: Vec<(f64, f64)> = Vec::with_capacity(points.len());
    for pt in &mut points {
        let base_x = pt.cx;
        let base_y = pt.cy;
        let mut nudge = 0.0_f64;
        for step in 0..6 {
            let candidate = if step == 0 {
                0.0
            } else if step % 2 == 1 {
                ((step + 1) / 2) as f64 * 14.5
            } else {
                -((step / 2) as f64 * 14.5)
            };
            let tx = (base_x + candidate).clamp(pad_l + 8.0, pad_l + plot_w - 8.0);
            if placed_pts
                .iter()
                .all(|&(ox, oy)| (ox - tx).hypot(oy - base_y) >= 13.5)
            {
                nudge = tx - base_x;
                break;
            }
        }
        pt.cx = base_x + nudge;
        placed_pts.push((pt.cx, pt.cy));
    }

    let mut s = String::with_capacity(12288);
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="Scaling Curve: Parameter Count vs Error Reduction Ratio on tpl1_novel_dsl">"#
    );
    s.push_str(
        r##"<defs>
  <linearGradient id="scBg" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#0d1117"/>
    <stop offset="100%" stop-color="#111827"/>
  </linearGradient>
</defs>
<rect width="100%" height="100%" rx="12" fill="url(#scBg)" stroke="#243041" stroke-width="1"/>
"##,
    );
    let _ = writeln!(
        s,
        r##"<text x="{pad_l}" y="28" fill="#f3f4f6" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="16" font-weight="700">Scaling Curve — Error Reduction Ratio vs. Model Size (tpl1_novel_dsl)</text>"##
    );
    let _ = writeln!(
        s,
        r##"<text x="{pad_l}" y="45" fill="#9ca3af" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11">standard-v1 track · log-scale params (0.5B–30B) · connected lines show same-family base scaling ladders</text>"##
    );

    // Compact legend bar.
    s.push_str(
        r##"<circle cx="79" cy="61" r="4.5" fill="#9ca3af"/><text x="89" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">bf16 dense</text>
<polygon points="159,56 164,61 159,66 154,61" fill="#9ca3af" stroke="#f3f4f6" stroke-width="1"/><text x="169" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">pre-quant (modelopt/mxfp4)</text>
<circle cx="322" cy="61" r="4" fill="#f59e0b"/><text x="330" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">CN</text>
<circle cx="358" cy="61" r="4" fill="#60a5fa"/><text x="366" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">US</text>
<circle cx="394" cy="61" r="4" fill="#a78bfa"/><text x="402" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">EU</text>
<line x1="432" y1="61" x2="452" y2="61" stroke="#f59e0b" stroke-width="2"/><text x="457" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">Qwen3/3.5 ladder</text>
<line x1="560" y1="61" x2="580" y2="61" stroke="#60a5fa" stroke-width="2"/><text x="585" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">Gemma 4 ladder</text>
<circle cx="680" cy="61" r="4.5" fill="#9ca3af"/><circle cx="680" cy="61" r="1.9" fill="#0d1117"/><text x="689" y="64.5" fill="#d1d5db" font-family="ui-sans-serif,system-ui,sans-serif" font-size="10">instruct (ringed)</text>
"##,
    );

    // Subtle shaded zone for pre-quantized Tier 3 models (>=16B).
    let t3_x = sx(16.0);
    let _ = writeln!(
        s,
        r##"<rect x="{t3_x:.1}" y="{pad_t:.1}" width="{:.1}" height="{plot_h:.1}" fill="#a78bfa" fill-opacity="0.04"/>"##,
        pad_l + plot_w - t3_x
    );
    let _ = writeln!(
        s,
        r##"<text x="{:.1}" y="{:.1}" fill="#6b7280" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9">Tier 3 pre-quantized zone</text>"##,
        pad_l + plot_w - 6.0,
        pad_t + 12.0
    );

    // Log-scale vertical gridlines.
    for tick in [0.5_f64, 1.0, 2.0, 4.0, 8.0, 16.0, 30.0] {
        let x = sx(tick);
        let _ = writeln!(
            s,
            r##"<line x1="{x:.1}" y1="{pad_t:.1}" x2="{x:.1}" y2="{:.1}" stroke="#1f2937" stroke-width="1"/>"##,
            pad_t + plot_h
        );
        let lbl = if tick < 1.0 {
            format!("{tick:.1}B")
        } else {
            format!("{tick:.0}B")
        };
        let _ = writeln!(
            s,
            r##"<text x="{x:.1}" y="{:.1}" fill="#9ca3af" text-anchor="middle" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10">{lbl}</text>"##,
            pad_t + plot_h + 18.0
        );
    }

    // Horizontal gridlines in 25% ERR steps.
    let mut y_tick = y_min;
    while y_tick <= y_max + 0.1 {
        let y = sy(y_tick);
        let is_zero = y_tick.abs() < 0.1;
        let stroke = if is_zero { "#4b5563" } else { "#1f2937" };
        let dash = if is_zero {
            r#"stroke-dasharray="5 4""#
        } else {
            ""
        };
        let _ = writeln!(
            s,
            r##"<line x1="{pad_l:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{stroke}" stroke-width="1" {dash}/>"##,
            pad_l + plot_w
        );
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="{:.1}" fill="#9ca3af" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10">{y_tick:.0}%</text>"##,
            pad_l - 10.0,
            y + 3.5
        );
        y_tick += 25.0;
    }

    // Connect same-family base scaling ladders (Qwen3/3.5 and Gemma 4).
    let ladders: [(&str, &str, &str); 2] = [
        ("qwen/qwen3", "Qwen3/3.5", "#f59e0b"),
        ("google/gemma-4", "Gemma 4", "#60a5fa"),
    ];
    for (prefix, _name, color) in ladders {
        let mut ladder_pts: Vec<(f64, f64, f64)> = points
            .iter()
            .filter(|pt| pt.is_base && pt.er.record.model.to_ascii_lowercase().starts_with(prefix))
            .map(|pt| (pt.params_b, pt.cx, pt.cy))
            .collect();
        ladder_pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        if ladder_pts.len() >= 2 {
            let poly: Vec<String> = ladder_pts
                .iter()
                .map(|(_, x, y)| format!("{x:.1},{y:.1}"))
                .collect();
            let _ = writeln!(
                s,
                r##"<polyline fill="none" stroke="{color}" stroke-opacity="0.78" stroke-width="2.2" stroke-linejoin="round" points="{}"/>"##,
                poly.join(" ")
            );
        }
    }

    // Axis titles.
    let _ = writeln!(
        s,
        r##"<text x="{:.1}" y="{:.1}" fill="#d1d5db" text-anchor="middle" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11.5" font-weight="600">Parameter Count (Billions, log scale)</text>"##,
        pad_l + plot_w / 2.0,
        height - 17.0
    );
    let _ = writeln!(
        s,
        r##"<text x="22" y="{:.1}" fill="#d1d5db" text-anchor="middle" transform="rotate(-90 22 {:.1})" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11.5" font-weight="600">Error Reduction Ratio (ERR %)</text>"##,
        pad_t + plot_h / 2.0,
        pad_t + plot_h / 2.0
    );

    // Draw markers.
    for pt in &points {
        let reg = pt.er.record.region.as_deref().unwrap_or("--");
        let color = region_color(reg);
        let title = format!(
            "[{}] {} ({:.1}B, {}, {}): ERR={:.1}%, delta={:+.2} pts, grade={}",
            reg,
            short_model(&pt.er.record.model),
            pt.params_b,
            pt.quant,
            if pt.is_base { "base" } else { "instruct" },
            pt.err_pct,
            pt.er.record.delta_pts,
            pt.er.malleability_grade
        );
        let stroke = if pt.er.on_pareto_frontier {
            "#fef3c7"
        } else if pt.quant != "bf16" {
            "#f3f4f6"
        } else {
            "#0d1117"
        };
        let sw = if pt.er.on_pareto_frontier { 2.0 } else { 1.4 };
        if pt.quant != "bf16" {
            let r = 7.5_f64;
            let _ = writeln!(
                s,
                r##"<g><title>{}</title><polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{color}" fill-opacity="0.92" stroke="{stroke}" stroke-width="{sw:.1}"/></g>"##,
                xml_escape(&title),
                pt.cx,
                pt.cy - r,
                pt.cx + r,
                pt.cy,
                pt.cx,
                pt.cy + r,
                pt.cx - r,
                pt.cy
            );
        } else {
            let r = 6.2_f64;
            let inner = if !pt.is_base {
                format!(
                    r##"<circle cx="{:.1}" cy="{:.1}" r="2.3" fill="#0d1117"/>"##,
                    pt.cx, pt.cy
                )
            } else {
                String::new()
            };
            let _ = writeln!(
                s,
                r##"<g><title>{}</title><circle cx="{:.1}" cy="{:.1}" r="{r:.1}" fill="{color}" fill-opacity="0.92" stroke="{stroke}" stroke-width="{sw:.1}"/>{inner}</g>"##,
                xml_escape(&title),
                pt.cx,
                pt.cy
            );
        }
    }

    // Collision-free multi-radius label placement for all plotted points.
    let dot_obstacles: Vec<(f64, f64, f64, f64)> = points
        .iter()
        .map(|pt| (pt.cx - 8.5, pt.cy - 8.5, pt.cx + 8.5, pt.cy + 8.5))
        .collect();
    let mut label_obstacles: Vec<(f64, f64, f64, f64)> = vec![estimate_text_box(
        pad_l + plot_w - 6.0,
        pad_t + 12.0,
        "end",
        "Tier 3 pre-quantized zone",
        9.0,
    )];
    let bounds = (
        pad_l + 2.0,
        pad_t + 2.0,
        pad_l + plot_w - 2.0,
        pad_t + plot_h - 2.0,
    );
    let label_fs = 9.5_f64;
    let mut leaders_svg = String::new();
    let mut labels_svg = String::new();
    for pt in &points {
        let short = short_model(&pt.er.record.model)
            .replace("-Instruct-2512", "-Inst")
            .replace("-Instruct-2509", "-Inst")
            .replace("-instruct", "-inst")
            .replace("Inkling-2-Mini-Base", "Inkling-2-Mini-B");
        let label = if pt.quant != "bf16" {
            format!("{short} ({})", pt.quant)
        } else {
            short
        };
        let base_r = 10.0_f64;
        let placed = place_label_collision_free(
            pt.cx,
            pt.cy,
            base_r,
            &label,
            label_fs,
            &LabelContext {
                bounds,
                obstacles: &label_obstacles,
                dot_obstacles: &dot_obstacles,
            },
        );
        label_obstacles.push(placed.rect);
        if placed.edge_dist > 1.4 * base_r {
            let vx = placed.nx - pt.cx;
            let vy = placed.ny - pt.cy;
            let vlen = vx.hypot(vy);
            if vlen > 8.5 {
                let lx0 = pt.cx + (vx / vlen) * 7.5;
                let ly0 = pt.cy + (vy / vlen) * 7.5;
                let _ = writeln!(
                    leaders_svg,
                    r##"<line x1="{lx0:.1}" y1="{ly0:.1}" x2="{:.1}" y2="{:.1}" stroke="#4b5563" stroke-opacity="0.72" stroke-width="0.9"/>"##,
                    placed.nx, placed.ny
                );
            }
        }
        let fill = if pt.er.on_pareto_frontier {
            "#fef3c7"
        } else {
            "#d1d5db"
        };
        let _ = writeln!(
            labels_svg,
            r##"<text class="pt-label" x="{:.1}" y="{:.1}" fill="{fill}" text-anchor="{}" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="{label_fs:.1}" font-weight="600">{}</text>"##,
            placed.tx,
            placed.ty,
            placed.anchor,
            xml_escape(&label)
        );
    }
    s.push_str(&leaders_svg);
    s.push_str(&labels_svg);

    s.push_str("</svg>\n");
    s
}

/// 6. Standalone compact `880×236` dark-theme GitHub profile summary hero card.
pub fn render_profile_card_svg(index: &LeaderboardIndex) -> String {
    let width = 880_u32;
    let height = 236_u32;

    let matrix_label = match index.launch_matrix {
        Some(ref ms) => format!("{}/{}", ms.covered_models, ms.total_models),
        None => "-".to_string(),
    };
    let top_mal_rec = index
        .records
        .iter()
        .filter_map(|r| r.record.malleability_per_tv.map(|m| (m, r)))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let (best_mal, top_mal_model) = match top_mal_rec {
        Some((m, r)) => (m, short_model(&r.record.model)),
        None => (0.0, "-".to_string()),
    };

    // Derive Gemma 4 4B -> 12B jump dynamically from records.
    let gemma_4b = index
        .records
        .iter()
        .filter(|r| {
            r.record.model.eq_ignore_ascii_case("google/gemma-4-E4B")
                && r.record.task == "tpl1_novel_dsl"
                && r.record.track.as_deref() == Some("standard-v1")
        })
        .max_by(|a, b| {
            a.record
                .error_reduction_ratio
                .total_cmp(&b.record.error_reduction_ratio)
        });
    let gemma_12b = index
        .records
        .iter()
        .filter(|r| {
            r.record.model.eq_ignore_ascii_case("google/gemma-4-12B")
                && r.record.task == "tpl1_novel_dsl"
                && r.record.track.as_deref() == Some("standard-v1")
        })
        .max_by(|a, b| {
            a.record
                .error_reduction_ratio
                .total_cmp(&b.record.error_reduction_ratio)
        });
    let (gemma_val, gemma_sub) = match (gemma_4b, gemma_12b) {
        (Some(r4), Some(r12)) => {
            let e4 = r4.record.error_reduction_ratio * 100.0;
            let e12 = r12.record.error_reduction_ratio * 100.0;
            (
                format!("{:+.1} pp", e12 - e4),
                format!("ERR {e4:.1}% → {e12:.1}%"),
            )
        }
        _ => ("pending".to_string(), "tpl1 base scaling".to_string()),
    };

    let mut pareto_recs: Vec<&EnrichedRecord> = index
        .records
        .iter()
        .filter(|r| r.on_pareto_frontier)
        .collect();
    pareto_recs.sort_by(|a, b| {
        b.record
            .malleability_per_tv
            .unwrap_or(f64::NEG_INFINITY)
            .total_cmp(&a.record.malleability_per_tv.unwrap_or(f64::NEG_INFINITY))
    });

    let mut s = String::with_capacity(8192);
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="trialproof live benchmark summary card">"#
    );
    s.push_str(
        r##"<defs>
  <linearGradient id="pcBg" x1="0%" y1="0%" x2="100%" y2="100%">
    <stop offset="0%" stop-color="#0b0f17"/>
    <stop offset="55%" stop-color="#0f1520"/>
    <stop offset="100%" stop-color="#111827"/>
  </linearGradient>
  <linearGradient id="pcAccent" x1="0%" y1="0%" x2="100%" y2="0%">
    <stop offset="0%" stop-color="#f59e0b"/>
    <stop offset="50%" stop-color="#2dd4bf"/>
    <stop offset="100%" stop-color="#60a5fa"/>
  </linearGradient>
</defs>
<rect width="880" height="236" rx="14" fill="url(#pcBg)" stroke="#243041" stroke-width="1"/>
<rect x="0" y="0" width="880" height="4" rx="2" fill="url(#pcAccent)"/>
<text x="24" y="34" fill="#f3f4f6" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="22" font-weight="800" letter-spacing="-0.02em">trial<tspan fill="#f59e0b">proof</tspan></text>
<text x="140" y="32" fill="#9ca3af" font-family="ui-sans-serif,system-ui,-apple-system,sans-serif" font-size="11.5">Open-Weight Model Malleability Benchmark · CN / US / EU</text>
<rect x="652" y="16" width="90" height="22" rx="11" fill="#131b28" stroke="#283549" stroke-width="1"/>
<text x="697" y="30.5" fill="#d1d5db" text-anchor="middle" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5">TPL-1 DSL</text>
<rect x="750" y="16" width="106" height="22" rx="11" fill="#131b28" stroke="#283549" stroke-width="1"/>
<text x="803" y="30.5" fill="#2dd4bf" text-anchor="middle" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5">zero-CDN live</text>
"##,
    );

    let runs_sub = if index.verified_receipt_count > 0 {
        format!(
            "{} rec · {} seal · {} dev",
            index.verified_receipt_count, index.sealed_paired_count, index.dev_screening_count
        )
    } else {
        format!(
            "{} sealed · {} dev",
            index.sealed_paired_count, index.dev_screening_count
        )
    };
    let kpis: [(&str, String, String, &str); 4] = [
        (
            "VERIFIED RUNS",
            index.record_count.to_string(),
            runs_sub,
            "#f3f4f6",
        ),
        (
            "LAUNCH MATRIX",
            matrix_label,
            "3 tiers · Apache / MIT".to_string(),
            "#2dd4bf",
        ),
        (
            "PEAK MALLEABILITY",
            format!("{best_mal:.1}"),
            format!("pts/TV · {top_mal_model}"),
            "#f59e0b",
        ),
        ("GEMMA 4 4B → 12B", gemma_val, gemma_sub, "#60a5fa"),
    ];
    for (i, (label, val, sub, color)) in kpis.iter().enumerate() {
        let x = 24.0 + i as f64 * 211.0;
        let _ = writeln!(
            s,
            r##"<rect x="{x:.1}" y="54" width="199" height="64" rx="10" fill="#0d131d" stroke="#223044" stroke-width="1"/>"##
        );
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="72" fill="#9ca3af" font-family="ui-sans-serif,system-ui,sans-serif" font-size="9.5" font-weight="600" letter-spacing="0.06em">{label}</text>"##,
            x + 14.0
        );
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="97" fill="{color}" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="20" font-weight="700">{val}</text>"##,
            x + 14.0
        );
        let _ = writeln!(
            s,
            r##"<text x="{:.1}" y="111" fill="#6b7280" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9">{sub}</text>"##,
            x + 14.0
        );
    }

    // Bottom left: Top Pareto Winners.
    let _ = writeln!(
        s,
        r##"<rect x="24" y="130" width="410" height="78" rx="10" fill="#0d131d" stroke="#223044" stroke-width="1"/>
<text x="38" y="148" fill="#f59e0b" font-family="ui-sans-serif,system-ui,sans-serif" font-size="9.5" font-weight="700" letter-spacing="0.06em">TOP PARETO WINNERS ({} FRONTIER RUNS)</text>"##,
        index.pareto_frontier_ids.len()
    );
    for (idx, er) in pareto_recs.iter().take(3).enumerate() {
        let y = 166.0 + idx as f64 * 17.0;
        let model = short_model(&er.record.model);
        let task = er
            .record
            .task
            .replace("tpl1_novel_dsl", "tpl1")
            .replace("text2sql_heldout", "sql-ho");
        let mal = er.record.malleability_per_tv.unwrap_or(0.0);
        let _ = writeln!(
            s,
            r##"<circle cx="42" cy="{:.1}" r="2.6" fill="#f59e0b"/><text x="51" y="{y:.1}" fill="#e5e7eb" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10">{}</text><text x="278" y="{y:.1}" fill="#9ca3af" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.5">{}</text><text x="420" y="{y:.1}" fill="#2dd4bf" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="10" font-weight="700">{mal:.1} pts/TV</text>"##,
            y - 3.0,
            xml_escape(&model),
            xml_escape(&task)
        );
    }

    // Bottom right: Live Crystallization Gaps.
    let _ = writeln!(
        s,
        r##"<rect x="446" y="130" width="410" height="78" rx="10" fill="#0d131d" stroke="#223044" stroke-width="1"/>
<text x="460" y="148" fill="#60a5fa" font-family="ui-sans-serif,system-ui,sans-serif" font-size="9.5" font-weight="700" letter-spacing="0.06em">CRYSTALLIZATION GAPS ({} PAIRS · BASE - INST ERR)</text>"##,
        index.crystallization_gaps.len()
    );
    let mut top_gaps: Vec<_> = index.crystallization_gaps.iter().collect();
    top_gaps.sort_by(|a, b| {
        b.crystallization_gap
            .abs()
            .total_cmp(&a.crystallization_gap.abs())
            .then_with(|| a.model_family.cmp(&b.model_family))
    });
    for (idx, gap) in top_gaps.into_iter().take(4).enumerate() {
        let col = idx % 2;
        let row = idx / 2;
        let gx = 460.0 + col as f64 * 194.0;
        let gy = 158.0 + row as f64 * 22.0;
        let gap_pct = gap.crystallization_gap * 100.0;
        let gap_color = if gap_pct > 5.0 {
            "#f87171"
        } else if gap_pct < -5.0 {
            "#2dd4bf"
        } else {
            "#f59e0b"
        };
        let gap_str = if gap_pct.abs() < 0.05 {
            "0.0%".to_string()
        } else {
            format!("{gap_pct:+.1}%")
        };
        let fam = short_family(&gap.model_family);
        let _ = writeln!(
            s,
            r##"<rect x="{gx:.1}" y="{gy:.1}" width="184" height="18" rx="4" fill="#121a28" stroke="#233044" stroke-width="0.8"/>
<text x="{:.1}" y="{:.1}" fill="#e5e7eb" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.2">{}</text>
<text x="{:.1}" y="{:.1}" fill="{gap_color}" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9.2" font-weight="700">{gap_str}</text>"##,
            gx + 7.0,
            gy + 12.2,
            xml_escape(&fam),
            gx + 177.0,
            gy + 12.2
        );
    }

    s.push_str(
        r##"<text x="24" y="224" fill="#6b7280" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9">trialproof.dev · trialproof-run-v1</text>
<text x="856" y="224" fill="#6b7280" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,monospace" font-size="9">paired Base → Post-RL · 256 TPL-1 / 512 SQL anchors</text>
</svg>
"##,
    );
    s
}
/// Render the self-contained, zero-CDN interactive HTML5 leaderboard page.
pub fn render_index_html(index: &LeaderboardIndex) -> String {
    let data_json = serde_json::to_string(index)
        .expect("serialize index")
        .replace("</", "<\\/");
    let frontier_svg = render_malleability_svg(&index.records);
    let scaling_svg = render_scaling_curve_svg(&index.records, index.launch_matrix.as_ref());
    let ladder_svg = render_gain_ladder_svg(&index.records);
    let matrix_svg = render_region_matrix_svg(index.launch_matrix.as_ref());
    let ch_svg = render_crystallization_headroom_svg(&index.records);
    let profile_svg = render_profile_card_svg(index);
    let matrix_total = index
        .launch_matrix
        .as_ref()
        .map(|ms| ms.total_models)
        .unwrap_or(0);

    let best_mal = index
        .records
        .iter()
        .filter_map(|r| r.record.malleability_per_tv)
        .fold(0.0_f64, f64::max);
    let best_gain = index
        .records
        .iter()
        .map(|r| r.record.delta_pts)
        .fold(0.0_f64, f64::max);
    let matrix_label = match index.launch_matrix {
        Some(ref ms) => format!("{}/{}", ms.covered_models, ms.total_models),
        None => "-".to_string(),
    };

    let mut html = String::with_capacity(49152);
    html.push_str(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>trialproof — Open-Weight Model Malleability &amp; Refinability Benchmark</title>
<style>
  :root {
    --bg: #070a0f; --panel: #0f141d; --panel-2: #141b27; --line: #232f42;
    --text: #f3f4f6; --muted: #9ca3af; --amber: #f59e0b; --teal: #2dd4bf;
    --blue: #60a5fa; --purple: #a78bfa; --red: #f87171; --green: #34d399;
    --mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    --sans: ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  }
  * { box-sizing: border-box; }
  body { margin: 0; background: radial-gradient(circle at 12% 0%, #162033 0%, var(--bg) 42%); color: var(--text); font-family: var(--sans); line-height: 1.5; }
  .wrap { max-width: 1180px; margin: 0 auto; padding: 32px 22px 64px; }
  header { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-end; gap: 18px; margin-bottom: 24px; border-bottom: 1px solid var(--line); padding-bottom: 18px; }
  .brand { font-size: 30px; font-weight: 800; letter-spacing: -0.03em; margin: 0; }
  .brand span { color: var(--amber); }
  .subtitle { color: var(--muted); font-size: 14px; max-width: 720px; margin: 6px 0 0; }
  .badge { font-family: var(--mono); font-size: 11px; padding: 4px 10px; border-radius: 999px; border: 1px solid var(--line); background: var(--panel); color: var(--muted); }
  .kpis { display: grid; grid-template-columns: repeat(auto-fit, minmax(175px, 1fr)); gap: 12px; margin-bottom: 22px; }
  .kpi { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 14px 16px; }
  .kpi .label { font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--muted); }
  .kpi .value { font-size: 24px; font-weight: 750; font-family: var(--mono); margin-top: 4px; }
  .kpi .sub { font-size: 11px; color: var(--muted); margin-top: 2px; }
  .charts { display: grid; grid-template-columns: 1fr; gap: 16px; margin-bottom: 22px; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 16px; overflow-x: auto; margin-bottom: 18px; }
  .card h2 { margin: 0 0 8px; font-size: 15px; }
  .card svg { display: block; width: 100%; height: auto; }
  .controls { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; justify-content: space-between; margin-bottom: 12px; }
  .pills { display: flex; flex-wrap: wrap; gap: 6px; }
  button.pill, select, input[type="search"] {
    background: var(--panel-2); color: var(--text); border: 1px solid var(--line);
    border-radius: 8px; padding: 6px 11px; font-size: 12px; font-family: var(--sans);
  }
  button.pill { cursor: pointer; }
  button.pill.active { border-color: var(--amber); color: var(--amber); background: rgba(245, 158, 11, 0.12); }
  input[type="search"] { min-width: 195px; }
  table { width: 100%; border-collapse: collapse; font-size: 13px; }
  th, td { text-align: left; padding: 9px 10px; border-bottom: 1px solid var(--line); vertical-align: middle; }
  th { font-size: 11px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); cursor: pointer; user-select: none; white-space: nowrap; }
  tr.data-row { cursor: pointer; }
  tr.data-row:hover { background: rgba(255,255,255,0.025); }
  .mono { font-family: var(--mono); }
  .num { text-align: right; font-family: var(--mono); white-space: nowrap; }
  .tier, .reg-badge { display: inline-block; font-family: var(--mono); font-size: 10.5px; padding: 2px 7px; border-radius: 999px; border: 1px solid; }
  .tier-verified_receipt { color: var(--amber); border-color: rgba(245,158,11,0.45); background: rgba(245,158,11,0.1); }
  .tier-sealed_paired { color: var(--teal); border-color: rgba(45,212,191,0.45); background: rgba(45,212,191,0.1); }
  .tier-dev_screening { color: var(--blue); border-color: rgba(96,165,250,0.45); background: rgba(96,165,250,0.1); }
  .tier-queued { color: var(--muted); border-color: var(--line); background: #0c1118; }
  .reg-CN { color: var(--amber); border-color: rgba(245,158,11,0.35); }
  .reg-US { color: var(--blue); border-color: rgba(96,165,250,0.35); }
  .reg-EU { color: var(--purple); border-color: rgba(167,139,250,0.35); }
  .quant-badge { display: inline-block; font-family: var(--mono); font-size: 10px; padding: 1px 6px; border-radius: 999px; border: 1px solid var(--line); color: var(--muted); background: var(--panel-2); }
  .quant-bf16 { color: #94a3b8; border-color: rgba(148,163,184,0.35); background: rgba(148,163,184,0.08); }
  .quant-modelopt { color: var(--amber); border-color: rgba(245,158,11,0.45); background: rgba(245,158,11,0.12); }
  .quant-mxfp4 { color: var(--purple); border-color: rgba(167,139,250,0.45); background: rgba(167,139,250,0.12); }
  .regime-badge { display: inline-block; font-family: var(--mono); font-size: 10.5px; padding: 2px 7px; border-radius: 999px; border: 1px solid; }
  .regime-freeze { color: var(--red); border-color: rgba(248,113,113,0.45); background: rgba(248,113,113,0.1); }
  .regime-instruct { color: var(--teal); border-color: rgba(45,212,191,0.45); background: rgba(45,212,191,0.1); }
  .regime-parity { color: var(--amber); border-color: rgba(245,158,11,0.4); background: rgba(245,158,11,0.08); }
  .regime-flat { color: var(--muted); border-color: var(--line); background: #0c1118; }
  .grade { display: inline-block; min-width: 28px; text-align: center; font-family: var(--mono); font-weight: 700; font-size: 11px; padding: 2px 6px; border-radius: 6px; background: var(--panel-2); border: 1px solid var(--line); }
  .verdict-badge { display: inline-block; font-family: var(--mono); font-size: 10px; font-weight: 600; padding: 2px 6px; border-radius: 999px; border: 1px solid; white-space: nowrap; margin-left: 4px; }
  .verdict-promoted { color: var(--green); border-color: rgba(52,211,153,0.45); background: rgba(52,211,153,0.1); }
  .verdict-veto { color: var(--red); border-color: rgba(248,113,113,0.45); background: rgba(248,113,113,0.1); }
  .verdict-none { color: var(--muted); border-color: var(--line); background: #0c1118; }
  .picker-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 10px; margin: 10px 0 12px; }
  .picker-grid label { display: block; font-size: 11px; color: var(--muted); margin-bottom: 4px; text-transform: uppercase; letter-spacing: 0.04em; }
  .picker-grid select { width: 100%; }
  .picker-out { background: #0a0e15; border: 1px solid var(--line); border-radius: 8px; padding: 12px 14px; font-size: 12.5px; }
  .drawer { background: #0a0e15; padding: 14px 16px; border-bottom: 1px solid var(--line); }
  .drawer-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 10px; margin-bottom: 8px; font-size: 12px; }
  .drawer-kv .k { color: var(--muted); font-size: 10.5px; text-transform: uppercase; letter-spacing: 0.05em; }
  .drawer-kv .v { font-family: var(--mono); word-break: break-all; margin-top: 2px; }
  pre.json-box { margin: 8px 0 0; padding: 10px; background: #070a0f; border: 1px solid var(--line); border-radius: 8px; font-family: var(--mono); font-size: 11px; max-height: 240px; overflow: auto; color: #d1d5db; }
  .validator textarea { width: 100%; min-height: 110px; background: #070a0f; color: var(--text); border: 1px solid var(--line); border-radius: 8px; padding: 10px; font-family: var(--mono); font-size: 12px; }
  .val-out { font-family: var(--mono); font-size: 12px; }
  .ok { color: var(--green); }
  .err { color: var(--red); }
  .dsl-box { background: #070a0f; border: 1px solid var(--line); border-radius: 8px; padding: 12px; font-family: var(--mono); font-size: 11.5px; color: #d1d5db; overflow-x: auto; }
  footer { margin-top: 28px; padding-top: 16px; border-top: 1px solid var(--line); color: var(--muted); font-size: 12px; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 10px; }
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div>
      <h1 class="brand">trial<span>proof</span></h1>
      <p class="subtitle">Treating open-weight models as <em>trainable materials</em>, not static statues. Comparing China, US, and European Apache-2.0/MIT models across Tier 1 (0.6B–4B), Tier 2 (7B–12B), and Tier 3 (20B–26B) on paired RL/SFT gain, drift efficiency, retention elasticity, Crystallization Gap, and zero-contamination <code>TPL-1</code> synthesis.</p>
    </div>
    <div style="display:flex;gap:8px;flex-wrap:wrap;">
      <span class="badge">trialproof-run-v1</span>
      <span class="badge">TPL-1 DSL</span>
      <span class="badge">zero-CDN offline</span>
    </div>
  </header>

"##,
    );

    let _ = writeln!(
        html,
        r##"  <section class="kpis">
    <div class="kpi"><div class="label">Verified Runs</div><div class="value">{}</div><div class="sub">{} receipt · {} sealed · {} dev</div></div>
    <div class="kpi"><div class="label">Launch Matrix</div><div class="value">{matrix_label}</div><div class="sub">3 Tiers (CN / US / EU)</div></div>
    <div class="kpi"><div class="label">Peak Malleability</div><div class="value">{best_mal:.1}</div><div class="sub">pts gained per 1.0 TV drift</div></div>
    <div class="kpi"><div class="label">Peak Paired Gain</div><div class="value">{best_gain:+.2}</div><div class="sub">percentage points vs. base</div></div>
    <div class="kpi"><div class="label">Pareto Frontier</div><div class="value">{}</div><div class="sub">non-dominated (gain vs. TV)</div></div>
  </section>"##,
        index.record_count,
        index.verified_receipt_count,
        index.sealed_paired_count,
        index.dev_screening_count,
        index.pareto_frontier_ids.len()
    );

    html.push_str(r##"  <section class="charts"><div class="card">"##);
    html.push_str(&frontier_svg);
    html.push_str(r##"</div><div class="card">"##);
    html.push_str(&scaling_svg);
    html.push_str(r##"</div><div class="card">"##);
    html.push_str(&ladder_svg);
    html.push_str(r##"</div><div class="card">"##);
    html.push_str(&matrix_svg);
    html.push_str(r##"</div><div class="card">"##);
    html.push_str(&ch_svg);
    html.push_str(r##"</div><div class="card"><h2>Shareable Profile Summary Card (<code>assets/profile-card.svg</code>)</h2>"##);
    html.push_str(&profile_svg);
    html.push_str(r##"</div></section>

  <section class="card">
    <h2>Interactive Fine-Tune Model Picker</h2>
    <p style="margin:0 0 8px;color:var(--muted);font-size:12.5px;">Select your hardware, region, and forgetting tolerance to identify the strongest positive-gain open-weight checkpoint to post-train (reads <code>min_vram_gb</code> from the launch matrix, prefers <code>Promoted</code> runs first, and keeps runs without measured retention data labeled as unmeasured).</p>
    <div class="picker-grid">
      <div><label for="pk-vram">Max GPU VRAM</label><select id="pk-vram"><option value="999">Any VRAM</option><option value="8">8 GB (edge)</option><option value="12">12 GB</option><option value="16">16 GB</option><option value="24" selected>24 GB (L4 / 4090)</option><option value="40">40 GB (A100-40)</option><option value="80">80 GB (A100-80)</option></select></div>
      <div><label for="pk-region">Region</label><select id="pk-region"><option value="all">All (CN / US / EU)</option><option value="CN">China (CN)</option><option value="US">United States (US)</option><option value="EU">Europe (EU)</option></select></div>
      <div><label for="pk-tier">Model Tier</label><select id="pk-tier"><option value="all">All Tiers</option><option value="tier1_edge_1_4b">Tier 1 (0.6B–4B)</option><option value="tier2_workstation_7_9b">Tier 2 (7B–12B)</option><option value="tier3_flagship_20_26b">Tier 3 (20B–26B)</option></select></div>
      <div><label for="pk-forget">Max Retention Drop</label><select id="pk-forget"><option value="999">Any</option><option value="5" selected>&lt;= 5.0 pts</option><option value="3.5">&lt;= 3.5 pts</option><option value="1">&lt;= 1.0 pt</option></select></div>
    </div>
    <div id="picker-out" class="picker-out"></div>
  </section>

  <section class="card">
    <div class="controls">
      <div class="pills" id="tier-pills">
        <button class="pill active" data-tier="all">All Tiers</button>
        <button class="pill" data-tier="verified_receipt">Verified Receipt</button>
        <button class="pill" data-tier="sealed_paired">Sealed Paired</button>
        <button class="pill" data-tier="dev_screening">Dev Screening</button>
      </div>
      <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;">
        <select id="region-filter" aria-label="Filter by region"><option value="all">All Regions</option><option value="CN">CN</option><option value="US">US</option><option value="EU">EU</option></select>
        <select id="regime-filter" aria-label="Filter by regime"><option value="all">All Regimes</option><option value="rlvr">rlvr</option><option value="sft">sft</option><option value="hybrid">hybrid</option></select>
        <select id="split-filter" aria-label="Filter by split"><option value="all">All Splits</option><option value="test">Sealed test only</option><option value="dev">Dev screening only</option></select>
        <select id="sort-key" aria-label="Sort runs"><option value="malleability">Sort: Malleability (d/TV)</option><option value="gain">Sort: Paired Gain (pts)</option><option value="err">Sort: ERR</option><option value="tv">Sort: Lowest TV</option><option value="speed">Sort: tok/s</option></select>
        <input type="search" id="search-box" placeholder="Search model, task..."/>
      </div>
    </div>
    <table>
      <thead>
        <tr>
          <th data-sort="model">Model / Region</th>
          <th data-sort="task">Task / Split</th>
          <th data-sort="gain" style="text-align:right">Base -> Cand (Gain)</th>
          <th data-sort="err" style="text-align:right">ERR</th>
          <th data-sort="tv" style="text-align:right">TV</th>
          <th data-sort="malleability" style="text-align:right">Mal (d/TV)</th>
          <th>Grade / Gate</th>
          <th>Evidence Tier</th>
        </tr>
      </thead>
      <tbody id="rows"></tbody>
    </table>
  </section>

  <section class="card">
    <h2>Crystallization Gaps (Base vs. Instruct Pairs)</h2>
    <p style="margin:0 0 10px;color:var(--muted);font-size:12.5px;">Measures post-training plasticity retention on identical <code>(task, split)</code> evaluations: <code>Gap = ERR(Base) - ERR(Instruct)</code>. Positive values indicate RL freezing in the instruct checkpoint; negative values indicate instruct advantage.</p>
    <table>
      <thead>
        <tr>
          <th>Model Family</th>
          <th>Task</th>
          <th style="text-align:right">Base ERR</th>
          <th style="text-align:right">Instruct ERR</th>
          <th style="text-align:right">Gap (Base - Inst)</th>
          <th>Regime Classification</th>
        </tr>
      </thead>
      <tbody id="gap-rows"></tbody>
    </table>
  </section>

  <section class="card">
    <h2>Opening Launch Roster Coverage (Three-Tier · CN / US / EU)</h2>
    <p style="margin:0 0 10px;color:var(--muted);font-size:12.5px;">All <span id="matrix-total-count">"##);
    let _ = write!(html, "{matrix_total}");
    html.push_str(
        r##"</span> permissive open-weight checkpoints scheduled for the three-tier launch benchmark across <code>text2sql</code>, <code>code_mbpp</code>, and zero-contamination <code>tpl1_novel_dsl</code>.</p>
    <table>
      <thead>
        <tr><th>Model</th><th>Region / Lab</th><th>Tier</th><th>Variant</th><th>Quant</th><th>License</th><th style="text-align:right">VRAM</th><th>Status</th></tr>
      </thead>
      <tbody id="matrix-rows"></tbody>
    </table>
  </section>

  <section class="card">
    <h2><code>TPL-1</code> — Zero-Contamination Procedural Policy DSL</h2>
    <p style="margin:0 0 8px;color:var(--muted);font-size:12.5px;">A pure-Rust &amp; Python deterministic mini-language generated fresh from a seed (cannot exist in any pretraining corpus), measuring genuine SFT + RL skill acquisition alongside multi-turn error repair.</p>
    <div class="dsl-box">WHEN flagged == true =&gt; SET 0;
WHEN score &gt;= 78 AND tier == gold =&gt; MUL 3;
WHEN region IN [us,eu] AND age &gt;= 25 =&gt; ADD 15;
ELSE =&gt; CLAMP 20 250</div>
  </section>

  <section class="card validator">
    <h2>Offline <code>trialproof-run-v1</code> Record Validator</h2>
    <p style="margin:0 0 10px;color:var(--muted);font-size:12.5px;">Paste any JSON exported from <code>durer trialproof-export</code>, <code>verl</code>, <code>SkyRL</code>, <code>TRL</code>, or <code>Tinker</code> to check schema, derived axes, and Pinsker inequality locally in your browser.</p>
    <textarea id="val-input" placeholder='{"schema":"trialproof-run-v1", ...}'></textarea>
    <div style="margin-top:8px;display:flex;gap:8px;align-items:center;">
      <button class="pill active" id="val-btn">Validate JSON</button>
      <span id="val-status" class="val-out"></span>
    </div>
  </section>

  <footer>
    <span>trialproof · vendor-neutral open-weight refinability benchmark · MIT License</span>
    <span>Click any leaderboard row to inspect hashes, retention deltas, compounding curves, and receipts</span>
  </footer>
</div>

<script id="trialproof-data" type="application/json">"##);
    html.push_str(&data_json);
    html.push_str(
        r##"</script>
<script>
(() => {
  const index = JSON.parse(document.getElementById("trialproof-data").textContent);
  const DATA = index;
  let activeTier = "all";
  let expandedId = null;

  const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;" }[c]));
  const fmt = (v, d=2) => (v === null || v === undefined || !Number.isFinite(v)) ? "-" : v.toFixed(d);
  const tierLabel = (t) => ({ verified_receipt: "Verified Receipt", sealed_paired: "Sealed Paired", dev_screening: "Dev Screening", queued: "Queued" }[t] || t);
  const matrixQuantByModel = {};
  const matrixVramByModel = {};
  if (DATA.launch_matrix && Array.isArray(DATA.launch_matrix.rows)) {
    for (const row of DATA.launch_matrix.rows) {
      if (row.spec && row.spec.model) {
        const key = row.spec.model.toLowerCase();
        if (row.spec.quant_format) matrixQuantByModel[key] = row.spec.quant_format;
        if (row.spec.min_vram_gb != null) matrixVramByModel[key] = row.spec.min_vram_gb;
      }
    }
  }
  const resolveQuant = (model, explicit) => explicit || matrixQuantByModel[(model || "").toLowerCase()] || null;
  const resolveVramGb = (r) => {
    const key = (r.model || "").toLowerCase();
    if (matrixVramByModel[key] != null) return matrixVramByModel[key];
    const p = r.params_b || 1.7;
    return p <= 1.8 ? 8 : (p <= 4.5 ? 16 : 24);
  };
  const gateVerdict = (r) => {
    const p = r.paired_stats ? r.paired_stats.promote : null;
    if (p === true) return { text: "Promoted", cls: "verdict-promoted", rank: 2 };
    if (p === false) return { text: "Gate Veto", cls: "verdict-veto", rank: 0 };
    return { text: "—", cls: "verdict-none", rank: 1 };
  };
  const verdictBadge = (r) => {
    const v = gateVerdict(r);
    return `<span class="verdict-badge ${v.cls}">${esc(v.text)}</span>`;
  };
  const quantBadge = (q) => {
    if (!q) return "";
    const low = String(q).toLowerCase();
    const cls = (low === "modelopt" || low === "mxfp4" || low === "bf16") ? `quant-${low}` : "quant-bf16";
    return `<span class="quant-badge ${cls}">${esc(q)}</span>`;
  };

  function sortRecords(list, key) {
    const copy = list.slice();
    copy.sort((a, b) => {
      const ra = a.record, rb = b.record;
      switch (key) {
        case "model": return ra.model.localeCompare(rb.model);
        case "task": return ra.task.localeCompare(rb.task);
        case "gain": return rb.delta_pts - ra.delta_pts;
        case "err": return rb.error_reduction_ratio - ra.error_reduction_ratio;
        case "tv": return (ra.tv_vs_base ?? 9) - (rb.tv_vs_base ?? 9);
        case "speed": return (rb.cand_tokens_per_s ?? -1) - (ra.cand_tokens_per_s ?? -1);
        default: return (rb.malleability_per_tv ?? -1e9) - (ra.malleability_per_tv ?? -1e9);
      }
    });
    return copy;
  }

  function render() {
    const split = document.getElementById("split-filter").value;
    const region = document.getElementById("region-filter").value;
    const regime = document.getElementById("regime-filter").value;
    const sortKey = document.getElementById("sort-key").value;
    const q = document.getElementById("search-box").value.trim().toLowerCase();

    const filtered = index.records.filter((er) => {
      if (activeTier !== "all" && er.tier !== activeTier) return false;
      if (split !== "all" && er.record.split !== split) return false;
      if (region !== "all" && (er.record.region || "") !== region) return false;
      if (regime !== "all" && (er.record.regime || "rlvr") !== regime) return false;
      if (q) {
        const qfmt = resolveQuant(er.record.model, er.record.quant_format) || "";
        const hay = [er.record.model, er.record.task, er.record.framework, er.record.lab, er.id, qfmt].join(" ").toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    const sorted = sortRecords(filtered, sortKey);
    const tbody = document.getElementById("rows");
    tbody.innerHTML = sorted.map((er) => {
      const r = er.record;
      const star = er.on_pareto_frontier ? ' <span style="color:var(--amber)" title="Pareto frontier">★</span>' : "";
      const regBadge = r.region ? `<span class="reg-badge reg-${esc(r.region)}">${esc(r.region)}</span> ` : "";
      const qBadge = quantBadge(resolveQuant(r.model, r.quant_format));
      const retSummary = r.retention
        ? Object.entries(r.retention).map(([k, v]) => `${esc(k)}: ${v.delta_pts >= 0 ? "+" : ""}${fmt(v.delta_pts, 1)} pts`).join(" · ")
        : "none";
      const refLine = r.reference_model
        ? `${esc(r.reference_model.model)} (${fmt(r.reference_model.accuracy * 100, 2)}%, ${fmt((r.reference_model.gap_closed_frac ?? 0) * 100, 1)}% gap closed)`
        : "none";
      const row = `<tr class="data-row" data-id="${esc(er.id)}">
        <td><strong>${esc(r.model)}</strong>${star}<div class="mono" style="font-size:11px;color:var(--muted)">${regBadge}${qBadge ? qBadge + " " : ""}${esc(r.framework || "unknown")} · n=${r.n}</div></td>
        <td>${esc(r.task)}<div class="mono" style="font-size:11px;color:var(--muted)">${esc(r.split)} · ${esc(r.regime || "rlvr")}</div></td>
        <td class="num">${fmt(r.base_accuracy * 100, 2)}% -> ${fmt(r.cand_accuracy * 100, 2)}% <strong style="color:${r.delta_pts >= 0 ? "var(--green)" : "var(--red)"}">(${r.delta_pts >= 0 ? "+" : ""}${fmt(r.delta_pts, 2)})</strong></td>
        <td class="num">${fmt(r.error_reduction_ratio * 100, 1)}%</td>
        <td class="num">${r.tv_vs_base != null ? fmt(r.tv_vs_base, 4) : "-"}</td>
        <td class="num">${r.malleability_per_tv != null ? fmt(r.malleability_per_tv, 1) : "-"}</td>
        <td><span class="grade">${esc(er.malleability_grade)}</span>${verdictBadge(r)}</td>
        <td><span class="tier tier-${esc(er.tier)}">${esc(tierLabel(er.tier))}</span></td>
      </tr>`;
      if (expandedId !== er.id) return row;
      return row + `<tr><td colspan="8" class="drawer">
        <div class="drawer-grid">
          <div class="drawer-kv"><div class="k">Canonical BLAKE3</div><div class="v">${esc(er.digest_blake3)}</div></div>
          <div class="drawer-kv"><div class="k">Manifest SHA-256</div><div class="v">${esc(r.manifest_sha256 || "null")}</div></div>
          <div class="drawer-kv"><div class="k">KL vs. Base</div><div class="v">${r.kl_vs_base != null ? fmt(r.kl_vs_base, 4) : "-"}</div></div>
          <div class="drawer-kv"><div class="k">Gate Verdict</div><div class="v">${verdictBadge(r)}</div></div>
          <div class="drawer-kv"><div class="k">Retention</div><div class="v">${retSummary}</div></div>
          <div class="drawer-kv"><div class="k">Reference Tier</div><div class="v">${refLine}</div></div>
          <div class="drawer-kv"><div class="k">Retention Elasticity</div><div class="v">${er.retention_elasticity != null ? fmt(er.retention_elasticity, 3) + " pts/+1 gain" : "-"}</div></div>
          <div class="drawer-kv"><div class="k">Ring-0 Merkle Root</div><div class="v">${esc(r.receipt?.merkle_root_hex || "none")}</div></div>
        </div>
        <pre class="json-box">${esc(JSON.stringify(r, null, 2))}</pre>
      </td></tr>`;
    }).join("");
    tbody.querySelectorAll("tr.data-row").forEach((tr) => {
      tr.addEventListener("click", () => {
        const id = tr.getAttribute("data-id");
        expandedId = (expandedId === id) ? null : id;
        render();
      });
    });
  }

  function renderGaps() {
    const body = document.getElementById("gap-rows");
    const gaps = DATA.crystallization_gaps || [];
    if (gaps.length === 0) {
      body.innerHTML = '<tr><td colspan="6" style="color:var(--muted)">No base-vs-instruct pairs measured yet.</td></tr>';
      return;
    }
    const byId = {};
    for (const er of DATA.records) byId[er.id] = er;
    const sorted = gaps.slice().sort((a, b) => Math.abs(b.crystallization_gap) - Math.abs(a.crystallization_gap));
    body.innerHTML = sorted.map((g) => {
      const gapPct = g.crystallization_gap * 100;
      const baseRec = byId[g.base_run_id];
      const runRegime = baseRec?.record?.regime || "rlvr";
      let cls = "regime-parity";
      let label = "Near Parity";
      let gapColor = "var(--amber)";
      if (gapPct > 5.0) {
        cls = "regime-freeze";
        label = "RL Freezing";
        gapColor = "var(--red)";
      } else if (gapPct < -5.0) {
        cls = "regime-instruct";
        label = "Instruct Advantage";
        gapColor = "var(--teal)";
      } else if (g.base_err >= 0.9 && g.instruct_err >= 0.9) {
        cls = "regime-parity";
        label = "Parity (Both Solved)";
        gapColor = "var(--amber)";
      } else if (g.base_err <= 0.1 && g.instruct_err <= 0.1) {
        cls = "regime-flat";
        label = "Parity (Both Flat)";
        gapColor = "var(--muted)";
      }
      const gapText = Math.abs(gapPct) < 0.05 ? "0.0%" : `${gapPct >= 0 ? "+" : ""}${fmt(gapPct, 1)}%`;
      const qBadge = quantBadge(baseRec ? resolveQuant(baseRec.record.model, baseRec.record.quant_format) : null);
      return `<tr>
        <td class="mono"><strong>${esc(g.model_family)}</strong>${qBadge ? " " + qBadge : ""}</td>
        <td class="mono">${esc(g.task)} <span style="color:var(--muted);font-size:11px">(${esc(g.split)})</span></td>
        <td class="num">${fmt(g.base_err * 100, 1)}%</td>
        <td class="num">${fmt(g.instruct_err * 100, 1)}%</td>
        <td class="num" style="color:${gapColor};font-weight:700">${gapText}</td>
        <td><span class="regime-badge ${cls}">${esc(label)}</span> <span class="quant-badge">${esc(runRegime)}</span></td>
      </tr>`;
    }).join("");
  }

  function renderMatrix() {
    const body = document.getElementById("matrix-rows");
    const ms = index.launch_matrix;
    if (!ms) { body.innerHTML = '<tr><td colspan="8" style="color:var(--muted)">No matrix loaded</td></tr>'; return; }
    body.innerHTML = ms.rows.map((row) => {
      const s = row.spec;
      const tierTxt = s.tier_class.startsWith("tier1") ? "Tier 1" : (s.tier_class.startsWith("tier2") ? "Tier 2" : "Tier 3");
      const cls = row.status === "queued" ? "queued" : row.status;
      return `<tr>
        <td class="mono"><strong>${esc(s.model)}</strong></td>
        <td><span class="reg-badge reg-${esc(s.region)}">${esc(s.region)}</span> ${esc(s.lab)}</td>
        <td class="mono">${tierTxt} (${fmt(s.params_b, 1)}B)</td>
        <td class="mono">${esc(s.variant)}</td>
        <td>${quantBadge(s.quant_format || "bf16")}</td>
        <td class="mono">${esc(s.license)}</td>
        <td class="num">${s.min_vram_gb} GB</td>
        <td><span class="tier tier-${esc(cls)}">${esc(tierLabel(row.status))}</span></td>
      </tr>`;
    }).join("");
  }

  function renderPicker() {
    const maxVram = Number(document.getElementById("pk-vram").value);
    const reg = document.getElementById("pk-region").value;
    const tier = document.getElementById("pk-tier").value;
    const maxForget = Number(document.getElementById("pk-forget").value);
    const out = document.getElementById("picker-out");

    const matching = index.records.filter((er) => {
      const r = er.record;
      if (reg !== "all" && (r.region || "") !== reg) return false;
      if (tier !== "all" && (r.tier_class || "") !== tier) return false;
      if (er.min_retention_delta_pts != null && er.min_retention_delta_pts < -maxForget) return false;
      return resolveVramGb(r) <= maxVram;
    });
    const positive = matching
      .filter((er) => er.record.delta_pts > 0)
      .sort((a, b) => {
        const va = gateVerdict(a.record).rank;
        const vb = gateVerdict(b.record).rank;
        if (vb !== va) return vb - va;
        const ma = a.record.malleability_per_tv ?? -Infinity;
        const mb = b.record.malleability_per_tv ?? -Infinity;
        if (mb !== ma) return mb - ma;
        return b.record.delta_pts - a.record.delta_pts;
      });
    const nonPositive = matching.filter((er) => er.record.delta_pts <= 0);

    const ms = index.launch_matrix;
    const queued = ms ? ms.rows.filter((row) =>
      row.status === "queued" &&
      row.spec.min_vram_gb <= maxVram &&
      (reg === "all" || row.spec.region === reg) &&
      (tier === "all" || row.spec.tier_class === tier)
    ) : [];

    if (positive.length > 0) {
      const top = positive[0];
      const r = top.record;
      const retTxt = top.min_retention_delta_pts != null
        ? `${fmt(top.min_retention_delta_pts, 1)} pts`
        : (maxForget < 999
          ? `unmeasured (not excluded by &lt;= ${fmt(maxForget, 1)} pt filter)`
          : "unmeasured");
      const klTxt = r.kl_vs_base != null ? fmt(r.kl_vs_base, 4) : "n/a";
      const vramGb = resolveVramGb(r);
      const isVeto = r.paired_stats && r.paired_stats.promote === false;
      const lead = isVeto
        ? `<strong style="color:var(--red)">Best positive-gain run (Gate Veto — no promoted run matches):</strong>`
        : `<strong style="color:var(--amber)">Recommended (measured):</strong>`;
      out.innerHTML = `${lead} <span class="mono">${esc(r.model)}</span> (${esc(r.task)}, ${esc(r.split)}) — <strong>Grade ${esc(top.malleability_grade)}</strong>${verdictBadge(r)}, <strong>${fmt(r.malleability_per_tv, 1)} pts/TV</strong>, gain <strong>+${fmt(r.delta_pts, 2)} pts</strong>, KL <strong>${klTxt}</strong>, min VRAM <strong>${vramGb} GB</strong>, worst retention delta ${retTxt}.`;
      return;
    }
    if (nonPositive.length > 0) {
      const queuedNote = queued.length > 0
        ? ` Queued candidates: ${queued.slice(0, 3).map((q) => `<span class="mono">${esc(q.spec.model)}</span>`).join(", ")}.`
        : "";
      out.innerHTML = `<strong style="color:var(--muted)">No positive-gain model matches these constraints.</strong> ${nonPositive.length} matching measured run(s) had <code>delta_pts &lt;= 0</code> and are not recommended.${queuedNote}`;
      return;
    }
    if (queued.length > 0) {
      out.innerHTML = `<strong style="color:var(--blue)">Queued in launch matrix (awaiting full sweep):</strong> ${queued.slice(0, 3).map((q) => `<span class="mono">${esc(q.spec.model)}</span>`).join(", ")}`;
    } else {
      out.textContent = "No models match those exact constraints.";
    }
  }

  document.querySelectorAll("#tier-pills button.pill").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("#tier-pills button.pill").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      activeTier = btn.getAttribute("data-tier");
      render();
    });
  });
  ["region-filter", "regime-filter", "split-filter", "sort-key"].forEach((id) => document.getElementById(id).addEventListener("change", render));
  document.getElementById("search-box").addEventListener("input", render);
  ["pk-vram", "pk-region", "pk-tier", "pk-forget"].forEach((id) => document.getElementById(id).addEventListener("change", renderPicker));
  document.querySelectorAll("th[data-sort]").forEach((th) => th.addEventListener("click", () => {
    document.getElementById("sort-key").value = th.getAttribute("data-sort");
    render();
  }));

  document.getElementById("val-btn").addEventListener("click", () => {
    const out = document.getElementById("val-status");
    let rec;
    try { rec = JSON.parse(document.getElementById("val-input").value); }
    catch (e) { out.className = "val-out err"; out.textContent = "Invalid JSON: " + e.message; return; }
    const errs = [];
    if (rec.schema !== "trialproof-run-v1") errs.push("schema must be 'trialproof-run-v1'");
    if (!(rec.n >= 30)) errs.push("n must be >= 30");
    if (!(rec.base_accuracy >= 0 && rec.base_accuracy <= 1)) errs.push("base_accuracy out of [0,1]");
    if (!(rec.cand_accuracy >= 0 && rec.cand_accuracy <= 1)) errs.push("cand_accuracy out of [0,1]");
    const expDelta = (rec.cand_accuracy - rec.base_accuracy) * 100;
    if (Math.abs(rec.delta_pts - expDelta) > 1e-3) errs.push(`delta_pts mismatch (expected ${expDelta.toFixed(4)})`);
    if (rec.tv_vs_base != null && rec.kl_vs_base != null) {
      const pinsker = Math.sqrt(Math.max(rec.kl_vs_base, 0) / 2);
      if (rec.tv_vs_base > pinsker + 1e-4) errs.push(`Pinsker violation: tv=${rec.tv_vs_base} > ${pinsker.toFixed(6)}`);
    }
    if (errs.length === 0) { out.className = "val-out ok"; out.textContent = `VALID (${rec.model}, ${rec.delta_pts >= 0 ? "+" : ""}${fmt(rec.delta_pts, 2)} pts)`; }
    else { out.className = "val-out err"; out.textContent = "INVALID: " + errs.join("; "); }
  });

  render();
  renderGaps();
  renderMatrix();
  renderPicker();
})();
</script>
</body>
</html>
"##,
    );
    html
}

/// Load and validate all `trialproof-run-v1` JSON records from `runs_dir`,
/// optionally join a `trialproof-suite-v1` launch matrix, and write all
/// zero-CDN static site files into `out_dir`.
pub fn build_site(
    runs_dir: &Path,
    out_dir: &Path,
    suite_path: Option<&Path>,
) -> Result<SiteBuildSummary, String> {
    if !runs_dir.is_dir() {
        return Err(format!("runs directory not found: {}", runs_dir.display()));
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(runs_dir).map_err(|e| format!("read_dir: {e}"))? {
        let entry = entry.map_err(|e| format!("dir entry: {e}"))?;
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("json") {
            files.push(p);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(format!("no .json records found in {}", runs_dir.display()));
    }

    let mut records = Vec::with_capacity(files.len());
    for file in files {
        let text =
            fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
        let rec: TrialproofRecord =
            serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", file.display()))?;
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

    records.sort_by(|a, b| {
        a.tier.cmp(&b.tier).then_with(|| {
            b.record
                .malleability_per_tv
                .unwrap_or(f64::NEG_INFINITY)
                .total_cmp(&a.record.malleability_per_tv.unwrap_or(f64::NEG_INFINITY))
        })
    });

    let pareto = compute_pareto_frontier(&records);
    let gaps = compute_crystallization_gaps(&records);
    let default_suite_path = Path::new("suites/suite-v1-launch.json");
    let launch_matrix = if let Some(sp) = suite_path {
        Some(compute_matrix_status(&load_launch_matrix(sp)?, &records))
    } else if default_suite_path.is_file() {
        Some(compute_matrix_status(
            &load_launch_matrix(default_suite_path)?,
            &records,
        ))
    } else {
        None
    };

    let suite = records
        .first()
        .map(|r| r.record.suite.clone())
        .unwrap_or_else(|| DEFAULT_SUITE.to_string());
    let index = LeaderboardIndex::from_records(suite, records, pareto, gaps, launch_matrix);

    let assets_dir = out_dir.join("assets");
    fs::create_dir_all(&assets_dir).map_err(|e| format!("mkdir {}: {e}", assets_dir.display()))?;

    let data_path = out_dir.join("data.json");
    let index_path = out_dir.join("index.html");
    let frontier_path = assets_dir.join("malleability-frontier.svg");
    let scaling_path = assets_dir.join("scaling-curve.svg");
    let ladder_path = assets_dir.join("gain-ladder.svg");
    let matrix_path = assets_dir.join("region-matrix.svg");
    let ch_path = assets_dir.join("crystallization-headroom.svg");
    let profile_path = assets_dir.join("profile-card.svg");

    let data_json = serde_json::to_string_pretty(&index).expect("serialize index") + "\n";
    let html = render_index_html(&index);
    let frontier_svg = render_malleability_svg(&index.records);
    let scaling_svg = render_scaling_curve_svg(&index.records, index.launch_matrix.as_ref());
    let ladder_svg = render_gain_ladder_svg(&index.records);
    let matrix_svg = render_region_matrix_svg(index.launch_matrix.as_ref());
    let ch_svg = render_crystallization_headroom_svg(&index.records);
    let profile_svg = render_profile_card_svg(&index);

    fs::write(&data_path, data_json).map_err(|e| format!("write data.json: {e}"))?;
    fs::write(&index_path, html).map_err(|e| format!("write index.html: {e}"))?;
    fs::write(&frontier_path, frontier_svg)
        .map_err(|e| format!("write malleability-frontier.svg: {e}"))?;
    fs::write(&scaling_path, scaling_svg).map_err(|e| format!("write scaling-curve.svg: {e}"))?;
    fs::write(&ladder_path, ladder_svg).map_err(|e| format!("write gain-ladder.svg: {e}"))?;
    fs::write(&matrix_path, matrix_svg).map_err(|e| format!("write region-matrix.svg: {e}"))?;
    fs::write(&ch_path, ch_svg).map_err(|e| format!("write crystallization-headroom.svg: {e}"))?;
    fs::write(&profile_path, profile_svg).map_err(|e| format!("write profile-card.svg: {e}"))?;

    Ok(SiteBuildSummary {
        out_dir: out_dir.to_path_buf(),
        record_count: index.record_count,
        pareto_count: index.pareto_frontier_ids.len(),
        gap_count: index.crystallization_gaps.len(),
        files_written: vec![
            index_path,
            data_path,
            frontier_path,
            scaling_path,
            ladder_path,
            matrix_path,
            ch_path,
            profile_path,
        ],
    })
}
