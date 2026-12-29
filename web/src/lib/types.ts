export interface PairedStats {
  z: number;
  mcnemar_p: number;
  e_value: number;
  discordant_gain?: number | null;
  discordant_loss?: number | null;
  promote?: boolean | null;
}

export interface ReferenceModel {
  model: string;
  accuracy: number;
  tokens_per_s?: number | null;
  gap_closed_frac?: number | null;
}

export interface RetentionSlice {
  n?: number;
  delta_pts: number;
  wins?: number | null;
  losses?: number | null;
  z?: number | null;
  pass?: boolean | null;
}

export interface Ring0Receipt {
  adapter_id: string;
  committed_version?: number | null;
  artifact_digest_hex: string;
  merkle_root_hex: string;
  leaf_index?: number | null;
  ring0_pubkey_hex: string;
  ring0_signature_hex: string;
}

export interface PreRlHeadroom {
  pass_at_1: number;
  pass_at_k: number;
  k: number;
  headroom_gap_pts: number;
  mean_token_entropy?: number | null;
  n?: number;
}

export interface LrBandwidth {
  lrs_tested: number[];
  lrs_improved: number;
  lrs_diverged: number;
  selected_lr?: number | null;
  survival_rate: number;
}

export interface CompoundingPoint {
  round: number;
  cand_accuracy: number;
  delta_pts?: number | null;
  tv_vs_base?: number | null;
  kl_vs_base?: number | null;
  promoted?: boolean | null;
  mean_abs_cosine_interference?: number | null;
}

export interface SchlierenDiff {
  stable_rank?: number | null;
  intruder_dims?: number | null;
  max_singular_ratio?: number | null;
  diff_card_url?: string | null;
}

export interface QuantizationFidelity {
  quant_format: string;
  quant_accuracy: number;
  retention_frac: number;
}

export interface TrialproofRecord {
  schema: string;
  suite: string;
  model: string;
  task: string;
  split: string;
  n: number;
  manifest_sha256?: string | null;
  attestation_digest_blake3?: string | null;
  base_accuracy: number;
  cand_accuracy: number;
  delta_pts: number;
  error_reduction_ratio: number;
  tv_vs_base?: number | null;
  kl_vs_base?: number | null;
  malleability_per_tv?: number | null;
  pinsker_looseness_x?: number | null;
  base_tokens_per_s?: number | null;
  cand_tokens_per_s?: number | null;
  repair_turns?: number | null;
  vote_n?: number | null;
  paired_stats?: PairedStats | null;
  reference_model?: ReferenceModel | null;
  retention?: Record<string, RetentionSlice> | null;
  receipt?: Ring0Receipt | null;
  run_id?: string | null;
  framework?: string | null;
  model_variant?: string | null;
  params_b?: number | null;
  license?: string | null;
  provenance_url?: string | null;
  notes?: string | null;
  region?: string | null;
  lab?: string | null;
  tier_class?: string | null;
  regime?: string | null;
  track?: string | null;
  quant_format?: string | null;
  grader_version?: string | null;
  pre_rl_headroom?: PreRlHeadroom | null;
  lr_bandwidth?: LrBandwidth | null;
  compounding_curve?: CompoundingPoint[] | null;
  schlieren_diff?: SchlierenDiff | null;
  quantization_fidelity?: QuantizationFidelity | null;
}

export interface EnrichedRecord {
  id: string;
  digest_blake3: string;
  tier: "verified_receipt" | "sealed_paired" | "dev_screening" | string;
  base_ci95: [number, number];
  cand_ci95: [number, number];
  recomputed_z: number | null;
  recomputed_mcnemar_p: number | null;
  recomputed_e_value: number | null;
  throughput_ratio: number | null;
  min_retention_delta_pts: number | null;
  retention_elasticity: number | null;
  malleability_grade: string;
  on_pareto_frontier: boolean;
  source_file: string;
  record: TrialproofRecord;
}

export interface CrystallizationGap {
  model_family: string;
  task: string;
  split: string;
  base_run_id: string;
  instruct_run_id: string;
  base_err: number;
  instruct_err: number;
  crystallization_gap: number;
}

export interface SuiteModelSpec {
  model: string;
  family: string;
  region: string;
  lab: string;
  tier_class: string;
  params_b: number;
  min_vram_gb: number;
  license: string;
  variant: "base" | "instruct" | string;
  paired_counterpart?: string | null;
  quant_format?: string | null;
  notes?: string | null;
}

export interface LaunchMatrixRow {
  spec: SuiteModelSpec;
  status: string;
  run_count: number;
  domains_covered: string[];
  best_gain_pts: number | null;
  best_malleability: number | null;
  best_grade: string | null;
  best_tier: string | null;
}

export interface ReferenceCeiling {
  model: string;
  region: string;
  params_b: number;
  license: string;
  target_tier: string;
}

export interface LaunchMatrix {
  suite: string;
  total_models: number;
  covered_models: number;
  queued_models: number;
  regions: Record<string, number>;
  rows: LaunchMatrixRow[];
  reference_ceilings: ReferenceCeiling[];
  domains: string[];
  retention_controls: string[];
}

export interface LeaderboardIndex {
  schema: string;
  suite: string;
  record_count: number;
  verified_receipt_count: number;
  sealed_paired_count: number;
  dev_screening_count: number;
  pareto_frontier_ids: string[];
  crystallization_gaps: CrystallizationGap[];
  launch_matrix: LaunchMatrix;
  records: EnrichedRecord[];
}

export interface SuiteSpec {
  schema: string;
  suite: string;
  description: string;
  models: SuiteModelSpec[];
  reference_ceilings: ReferenceCeiling[];
  domains: string[];
  retention_controls: string[];
}

export interface GeneratedBundle {
  index: LeaderboardIndex;
  suiteSpec: SuiteSpec;
}
