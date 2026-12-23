//! `trialproof`: Open-weight model malleability and refinability benchmark.
//!
//! Vendor-neutral validator, paired-statistics analyzer, deterministic `TPL-1`
//! zero-contamination policy DSL generator, two-tier launch matrix tracker,
//! and zero-CDN static leaderboard generator consuming canonical
//! `trialproof-run-v1` JSON records.

pub mod compare;
pub mod dsl;
pub mod render;
pub mod schema;
pub mod stats;
pub mod suite;
pub mod validate;

/// Canonical wire schema version for individual benchmark records.
pub const TRIALPROOF_SCHEMA: &str = "trialproof-run-v1";

/// Canonical schema version for generated leaderboard index files (`data.json`).
pub const TRIALPROOF_INDEX_SCHEMA: &str = "trialproof-index-v1";

/// Canonical schema version for the launch matrix definition JSON.
pub const TRIALPROOF_SUITE_SCHEMA: &str = "trialproof-suite-v1";

/// Default benchmark suite identifier.
pub const DEFAULT_SUITE: &str = "suite-v1";
