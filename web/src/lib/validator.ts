import { KL_GATE_MAX, TV_GATE_MAX } from "./picker.js";

export interface ValidationIssue {
  field: string;
  message: string;
}

export interface ClientValidationResult {
  valid: boolean;
  errors: ValidationIssue[];
  warnings: ValidationIssue[];
  computed: {
    deltaPts: number | null;
    err: number | null;
    malleabilityPerTv: number | null;
    pinskerBound: number | null;
    pinskerLooseness: number | null;
    klPass: boolean | null;
    tvPass: boolean | null;
    grade: string | null;
    verdict: string;
  };
}

const VALID_REGIONS = new Set(["CN", "US", "EU", "GLOBAL"]);
const VALID_REGIMES = new Set(["rlvr", "sft", "hybrid"]);
const VALID_TRACKS = new Set(["standard-v1", "open-v1"]);
const VALID_TIERS = new Set([
  "tier1_edge_1_4b",
  "tier2_workstation_7_9b",
  "tier3_flagship_20_26b",
]);
const HEX64_RE = /^[0-9a-fA-F]{64}$/;
const HEX128_RE = /^[0-9a-fA-F]{128}$/;
const QUANT_RE = /^[A-Za-z0-9_-]+$/;
const AXIS_TOL = 1e-3;
const PINSKER_TOL = 1e-4;

function hexToBytes(hex: string): Uint8Array<ArrayBuffer> {
  const buf = new ArrayBuffer(hex.length / 2);
  const bytes = new Uint8Array(buf);
  for (let i = 0; i < bytes.length; i++) {
    bytes[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  }
  return bytes;
}

function isNonNegSafeInt(v: unknown): v is number {
  return typeof v === "number" && Number.isInteger(v) && Number.isSafeInteger(v) && v >= 0;
}

/**
 * Cryptographically verify a `durer` Ring-0 Ed25519 receipt signature using Web Crypto API.
 * Mirrors `verify_receipt_signature` in `src/validate.rs` bit-for-bit:
 * `b"DURER-RECEIPT-V1\0" || committed_version.to_be_bytes() || artifact_digest_hex || b"\0" || merkle_root_hex || b"\0" || leaf_index.to_be_bytes()`
 */
export async function verifyReceiptSignature(
  receipt: Record<string, unknown>
): Promise<{ ok: true } | { ok: false; message: string }> {
  const committedVersion = receipt.committed_version;
  const digestHex = receipt.artifact_digest_hex;
  const rootHex = receipt.merkle_root_hex;
  const leafIndex = receipt.leaf_index;
  const pkHex = receipt.ring0_pubkey_hex;
  const sigHex = receipt.ring0_signature_hex;

  if (!isNonNegSafeInt(committedVersion)) {
    return {
      ok: false,
      message: "receipt.committed_version is required (non-negative integer) for signature verification.",
    };
  }
  if (typeof digestHex !== "string" || !HEX64_RE.test(digestHex)) {
    return {
      ok: false,
      message: "receipt.artifact_digest_hex must be 64 hexadecimal characters (32 bytes).",
    };
  }
  if (typeof rootHex !== "string" || !HEX64_RE.test(rootHex)) {
    return {
      ok: false,
      message: "receipt.merkle_root_hex must be 64 hexadecimal characters (32 bytes).",
    };
  }
  if (!isNonNegSafeInt(leafIndex)) {
    return {
      ok: false,
      message: "receipt.leaf_index is required (non-negative integer) for signature verification.",
    };
  }
  if (typeof pkHex !== "string" || !HEX64_RE.test(pkHex)) {
    return {
      ok: false,
      message: "receipt.ring0_pubkey_hex must be 64 hexadecimal characters (32 bytes).",
    };
  }
  if (typeof sigHex !== "string" || !HEX128_RE.test(sigHex)) {
    return {
      ok: false,
      message: "receipt.ring0_signature_hex must be 128 hexadecimal characters (64 bytes).",
    };
  }

  const subtle = globalThis.crypto?.subtle;
  if (!subtle) {
    return { ok: false, message: "Web Crypto API (crypto.subtle) is unavailable in this environment." };
  }

  let key: CryptoKey;
  try {
    key = await subtle.importKey("raw", hexToBytes(pkHex), { name: "Ed25519" }, false, ["verify"]);
  } catch (err) {
    return {
      ok: false,
      message: `receipt.ring0_pubkey_hex is not a valid Ed25519 public key: ${err instanceof Error ? err.message : String(err)}`,
    };
  }

  const enc = new TextEncoder();
  const prefix = enc.encode("DURER-RECEIPT-V1\0");
  const digestBytes = enc.encode(digestHex);
  const rootBytes = enc.encode(rootHex);
  const msg = new Uint8Array(
    prefix.length + 8 + digestBytes.length + 1 + rootBytes.length + 1 + 8
  );
  const dv = new DataView(msg.buffer);
  let offset = 0;
  msg.set(prefix, offset);
  offset += prefix.length;
  dv.setBigUint64(offset, BigInt(committedVersion), false);
  offset += 8;
  msg.set(digestBytes, offset);
  offset += digestBytes.length;
  msg[offset++] = 0;
  msg.set(rootBytes, offset);
  offset += rootBytes.length;
  msg[offset++] = 0;
  dv.setBigUint64(offset, BigInt(leafIndex), false);

  try {
    const valid = await subtle.verify("Ed25519", key, hexToBytes(sigHex), msg);
    if (!valid) {
      return { ok: false, message: "receipt Ed25519 signature verification failed." };
    }
    return { ok: true };
  } catch (err) {
    return {
      ok: false,
      message: `receipt Ed25519 signature verification failed: ${err instanceof Error ? err.message : String(err)}`,
    };
  }
}

export function hasReceiptSigningFields(receipt: unknown): receipt is Record<string, unknown> {
  if (!receipt || typeof receipt !== "object" || Array.isArray(receipt)) return false;
  const rc = receipt as Record<string, unknown>;
  return (
    rc.committed_version != null ||
    rc.artifact_digest_hex != null ||
    rc.merkle_root_hex != null ||
    rc.leaf_index != null ||
    rc.ring0_pubkey_hex != null ||
    rc.ring0_signature_hex != null
  );
}

function isFiniteNum(v: unknown): v is number {
  return typeof v === "number" && Number.isFinite(v);
}

function isNonEmptyStr(v: unknown): v is string {
  return typeof v === "string" && v.trim().length > 0;
}

function computeGrade(
  deltaPts: number,
  mal: number | null,
  err: number,
  minRetentionDelta: number | null
): string {
  if (deltaPts <= 0) return "D";
  const ret = minRetentionDelta ?? 0;
  if (mal !== null && mal >= 180 && err >= 0.15 && ret >= -5.0) return "A+";
  if (mal !== null && mal >= 100 && err >= 0.1 && ret >= -3.5) return "A";
  if (mal !== null && mal >= 50 && err >= 0.05 && ret >= -5.0) return "B";
  return "C";
}

export function validateRunJson(rawJson: string): ClientValidationResult {
  const errors: ValidationIssue[] = [];
  const warnings: ValidationIssue[] = [];

  const emptyComputed = {
    deltaPts: null,
    err: null,
    malleabilityPerTv: null,
    pinskerBound: null,
    pinskerLooseness: null,
    klPass: null,
    tvPass: null,
    grade: null,
    verdict: "Invalid JSON",
  };

  let data: unknown;
  try {
    data = JSON.parse(rawJson);
  } catch (err) {
    return {
      valid: false,
      errors: [
        {
          field: "json",
          message: `JSON parse error: ${err instanceof Error ? err.message : String(err)}`,
        },
      ],
      warnings,
      computed: emptyComputed,
    };
  }

  if (!data || typeof data !== "object" || Array.isArray(data)) {
    return {
      valid: false,
      errors: [{ field: "root", message: "Record must be a JSON object." }],
      warnings,
      computed: emptyComputed,
    };
  }

  const r = data as Record<string, unknown>;

  if (r.schema !== "trialproof-run-v1") {
    errors.push({
      field: "schema",
      message: `schema must be 'trialproof-run-v1', got '${String(r.schema)}'`,
    });
  }
  if (!isNonEmptyStr(r.suite)) {
    errors.push({ field: "suite", message: "suite must be a non-empty string." });
  }
  if (!isNonEmptyStr(r.model)) {
    errors.push({ field: "model", message: "model must be a non-empty string." });
  }
  if (!isNonEmptyStr(r.task)) {
    errors.push({ field: "task", message: "task must be a non-empty string." });
  }
  if (!isNonEmptyStr(r.split)) {
    errors.push({ field: "split", message: "split must be a non-empty string." });
  } else if (r.split !== "test") {
    warnings.push({
      field: "split",
      message: `split='${r.split}' (strict submission requires split='test').`,
    });
  }

  if (!isFiniteNum(r.n) || !Number.isInteger(r.n) || r.n < 30) {
    errors.push({
      field: "n",
      message: `n=${String(r.n)} must be an integer >= 30.`,
    });
  }

  const baseOk = isFiniteNum(r.base_accuracy) && r.base_accuracy >= 0 && r.base_accuracy <= 1;
  const candOk = isFiniteNum(r.cand_accuracy) && r.cand_accuracy >= 0 && r.cand_accuracy <= 1;
  if (!baseOk) {
    errors.push({
      field: "base_accuracy",
      message: `base_accuracy=${String(r.base_accuracy)} must be finite in [0, 1].`,
    });
  }
  if (!candOk) {
    errors.push({
      field: "cand_accuracy",
      message: `cand_accuracy=${String(r.cand_accuracy)} must be finite in [0, 1].`,
    });
  }

  const tv = r.tv_vs_base;
  const kl = r.kl_vs_base;
  const tvValid = tv === undefined || tv === null || (isFiniteNum(tv) && tv >= 0 && tv <= 1);
  const klValid = kl === undefined || kl === null || (isFiniteNum(kl) && kl >= 0);

  if (!tvValid) {
    errors.push({
      field: "tv_vs_base",
      message: `tv_vs_base=${String(tv)} must be finite in [0, 1].`,
    });
  }
  if (!klValid) {
    errors.push({
      field: "kl_vs_base",
      message: `kl_vs_base=${String(kl)} must be finite and >= 0.`,
    });
  }

  let pinskerBound: number | null = null;
  let pinskerLooseness: number | null = null;
  const hasTv = isFiniteNum(tv) && tv >= 0 && tv <= 1;
  const hasKl = isFiniteNum(kl) && kl >= 0;

  if (hasKl) {
    pinskerBound = Math.sqrt(kl / 2);
  }
  if (hasTv && hasKl && pinskerBound !== null) {
    if (tv > pinskerBound + PINSKER_TOL) {
      errors.push({
        field: "tv_vs_base",
        message: `Pinsker violation: tv_vs_base=${tv.toFixed(6)} > sqrt(kl_vs_base/2)=${pinskerBound.toFixed(6)}`,
      });
    }
    if (tv > 1e-12) {
      pinskerLooseness = pinskerBound / tv;
    }
  }

  let deltaPts: number | null = null;
  let errVal: number | null = null;
  let malleabilityPerTv: number | null = null;

  if (baseOk && candOk) {
    const base = r.base_accuracy as number;
    const cand = r.cand_accuracy as number;
    deltaPts = (cand - base) * 100;
    const denom = Math.max(1 - base, 1e-9);
    errVal = (cand - base) / denom;
    if (hasTv && tv > 1e-12) {
      malleabilityPerTv = deltaPts / tv;
    }

    if (!isFiniteNum(r.delta_pts)) {
      errors.push({ field: "delta_pts", message: "delta_pts must be a finite number." });
    } else if (Math.abs(r.delta_pts - deltaPts) > AXIS_TOL) {
      errors.push({
        field: "delta_pts",
        message: `delta_pts mismatch: got ${r.delta_pts}, expected ${deltaPts.toFixed(4)}.`,
      });
    }

    if (!isFiniteNum(r.error_reduction_ratio)) {
      errors.push({
        field: "error_reduction_ratio",
        message: "error_reduction_ratio must be a finite number.",
      });
    } else if (Math.abs(r.error_reduction_ratio - errVal) > AXIS_TOL) {
      errors.push({
        field: "error_reduction_ratio",
        message: `error_reduction_ratio mismatch: got ${r.error_reduction_ratio}, expected ${errVal.toFixed(6)}.`,
      });
    }

    if (r.malleability_per_tv !== undefined && r.malleability_per_tv !== null) {
      if (!isFiniteNum(r.malleability_per_tv)) {
        errors.push({
          field: "malleability_per_tv",
          message: "malleability_per_tv must be a finite number.",
        });
      } else if (malleabilityPerTv !== null) {
        const tol = Math.max(Math.abs(malleabilityPerTv) * 1e-3, AXIS_TOL);
        if (Math.abs(r.malleability_per_tv - malleabilityPerTv) > tol) {
          errors.push({
            field: "malleability_per_tv",
            message: `malleability_per_tv mismatch: got ${r.malleability_per_tv}, expected ${malleabilityPerTv.toFixed(4)}.`,
          });
        }
      }
    }

    if (r.pinsker_looseness_x !== undefined && r.pinsker_looseness_x !== null) {
      if (!isFiniteNum(r.pinsker_looseness_x)) {
        errors.push({
          field: "pinsker_looseness_x",
          message: "pinsker_looseness_x must be a finite number.",
        });
      } else if (pinskerLooseness !== null) {
        const tol = Math.max(Math.abs(pinskerLooseness) * 2e-3, AXIS_TOL);
        if (Math.abs(r.pinsker_looseness_x - pinskerLooseness) > tol) {
          errors.push({
            field: "pinsker_looseness_x",
            message: `pinsker_looseness_x mismatch: got ${r.pinsker_looseness_x}, expected ${pinskerLooseness.toFixed(3)}.`,
          });
        }
      }
    }
  }

  // Optional enum metadata
  if (r.region !== undefined && r.region !== null && !VALID_REGIONS.has(String(r.region))) {
    errors.push({
      field: "region",
      message: `region='${String(r.region)}' invalid; expected CN, US, EU, or GLOBAL.`,
    });
  }
  if (r.regime !== undefined && r.regime !== null && !VALID_REGIMES.has(String(r.regime))) {
    errors.push({
      field: "regime",
      message: `regime='${String(r.regime)}' invalid; expected rlvr, sft, or hybrid.`,
    });
  }
  if (r.track !== undefined && r.track !== null && !VALID_TRACKS.has(String(r.track))) {
    errors.push({
      field: "track",
      message: `track='${String(r.track)}' invalid; expected standard-v1 or open-v1.`,
    });
  }
  if (
    r.tier_class !== undefined &&
    r.tier_class !== null &&
    !VALID_TIERS.has(String(r.tier_class))
  ) {
    errors.push({
      field: "tier_class",
      message: `tier_class='${String(r.tier_class)}' invalid.`,
    });
  }
  if (
    r.quant_format !== undefined &&
    r.quant_format !== null &&
    (typeof r.quant_format !== "string" || !QUANT_RE.test(r.quant_format))
  ) {
    errors.push({
      field: "quant_format",
      message: `quant_format='${String(r.quant_format)}' must be non-empty ASCII alphanumeric/'-'/'_'.`,
    });
  }

  // Manifest hex check
  if (r.manifest_sha256 !== undefined && r.manifest_sha256 !== null) {
    if (typeof r.manifest_sha256 !== "string" || !HEX64_RE.test(r.manifest_sha256)) {
      errors.push({
        field: "manifest_sha256",
        message: "manifest_sha256 must be 64 hexadecimal characters (32 bytes).",
      });
    }
  } else {
    warnings.push({
      field: "manifest_sha256",
      message: "Omitted; sealed submissions should include manifest_sha256.",
    });
  }

  // Schlieren diff HTTPS check
  if (r.schlieren_diff && typeof r.schlieren_diff === "object" && !Array.isArray(r.schlieren_diff)) {
    const sd = r.schlieren_diff as Record<string, unknown>;
    if (sd.diff_card_url !== undefined && sd.diff_card_url !== null) {
      const url = String(sd.diff_card_url);
      if (
        !url.startsWith("https://") ||
        url.length <= "https://".length ||
        /\s/.test(url)
      ) {
        errors.push({
          field: "schlieren_diff.diff_card_url",
          message: `schlieren_diff.diff_card_url='${url}' must be a valid https:// URL.`,
        });
      }
    }
  }

  // Paired stats consistency
  let recordedPromote: boolean | null = null;
  if (r.paired_stats && typeof r.paired_stats === "object" && !Array.isArray(r.paired_stats)) {
    const ps = r.paired_stats as Record<string, unknown>;
    if (typeof ps.promote === "boolean") {
      recordedPromote = ps.promote;
    }
    if (isFiniteNum(ps.discordant_gain) && isFiniteNum(ps.discordant_loss) && isFiniteNum(r.n) && r.n >= 30) {
      const w = ps.discordant_gain;
      const l = ps.discordant_loss;
      if (w + l > r.n) {
        errors.push({
          field: "paired_stats",
          message: `discordant_gain (${w}) + discordant_loss (${l}) exceeds n (${r.n}).`,
        });
      } else if (baseOk && candOk) {
        const net = (w - l) / r.n;
        const diff = (r.cand_accuracy as number) - (r.base_accuracy as number);
        if (Math.abs(net - diff) > 2 / r.n + 1e-3) {
          errors.push({
            field: "paired_stats",
            message: `paired net gain (${net.toFixed(6)}) inconsistent with cand_accuracy - base_accuracy (${diff.toFixed(6)}).`,
          });
        }
      }
    }
  }

  // Retention worst delta
  let minRet: number | null = null;
  if (r.retention && typeof r.retention === "object" && !Array.isArray(r.retention)) {
    for (const v of Object.values(r.retention as Record<string, unknown>)) {
      if (v && typeof v === "object" && isFiniteNum((v as Record<string, unknown>).delta_pts)) {
        const d = (v as Record<string, unknown>).delta_pts as number;
        minRet = minRet === null ? d : Math.min(minRet, d);
      }
    }
  }

  const klPass = hasKl ? kl <= KL_GATE_MAX : null;
  const tvPass = hasTv ? tv <= TV_GATE_MAX : null;

  let verdict = "—";
  if (recordedPromote === true) verdict = "Promoted";
  else if (recordedPromote === false) {
    if (deltaPts !== null && deltaPts <= 0) verdict = "Rejected";
    else if (tvPass === false) verdict = "TV Veto";
    else if (klPass === false) verdict = "KL Veto";
    else verdict = "Gate Veto";
  } else if (deltaPts !== null && deltaPts <= 0) {
    warnings.push({ field: "delta_pts", message: "Non-positive gain (delta_pts <= 0)." });
  }

  if (klPass === false) {
    warnings.push({
      field: "kl_vs_base",
      message: `kl_vs_base=${(kl as number).toFixed(4)} exceeds standard-v1 KL gate (${KL_GATE_MAX}).`,
    });
  }
  if (tvPass === false) {
    warnings.push({
      field: "tv_vs_base",
      message: `tv_vs_base=${(tv as number).toFixed(4)} exceeds standard-v1 TV gate (${TV_GATE_MAX}).`,
    });
  }

  const grade =
    deltaPts !== null && errVal !== null
      ? computeGrade(deltaPts, malleabilityPerTv, errVal, minRet)
      : null;

  // Receipt format checks (cryptographic Ed25519 verification runs via verifyReceiptSignature / validateRunJsonAsync).
  if (hasReceiptSigningFields(r.receipt)) {
    const rc = r.receipt;
    if (!isNonNegSafeInt(rc.committed_version)) {
      errors.push({
        field: "receipt.committed_version",
        message: "receipt.committed_version is required (non-negative integer) for signature verification.",
      });
    }
    if (typeof rc.artifact_digest_hex !== "string" || !HEX64_RE.test(rc.artifact_digest_hex)) {
      errors.push({
        field: "receipt.artifact_digest_hex",
        message: "receipt.artifact_digest_hex must be 64 hexadecimal characters (32 bytes).",
      });
    }
    if (typeof rc.merkle_root_hex !== "string" || !HEX64_RE.test(rc.merkle_root_hex)) {
      errors.push({
        field: "receipt.merkle_root_hex",
        message: "receipt.merkle_root_hex must be 64 hexadecimal characters (32 bytes).",
      });
    }
    if (!isNonNegSafeInt(rc.leaf_index)) {
      errors.push({
        field: "receipt.leaf_index",
        message: "receipt.leaf_index is required (non-negative integer) for signature verification.",
      });
    }
    if (typeof rc.ring0_pubkey_hex !== "string" || !HEX64_RE.test(rc.ring0_pubkey_hex)) {
      errors.push({
        field: "receipt.ring0_pubkey_hex",
        message: "receipt.ring0_pubkey_hex must be 64 hexadecimal characters (32 bytes).",
      });
    }
    if (typeof rc.ring0_signature_hex !== "string" || !HEX128_RE.test(rc.ring0_signature_hex)) {
      errors.push({
        field: "receipt.ring0_signature_hex",
        message: "receipt.ring0_signature_hex must be 128 hexadecimal characters (64 bytes).",
      });
    }
  }

  return {
    valid: errors.length === 0,
    errors,
    warnings,
    computed: {
      deltaPts,
      err: errVal,
      malleabilityPerTv,
      pinskerBound,
      pinskerLooseness,
      klPass,
      tvPass,
      grade,
      verdict,
    },
  };
}

/** Full client-side validation including async Ed25519 receipt signature verification. */
export async function validateRunJsonAsync(rawJson: string): Promise<ClientValidationResult> {
  const syncRes = validateRunJson(rawJson);
  if (!syncRes.valid) return syncRes;

  let data: Record<string, unknown>;
  try {
    data = JSON.parse(rawJson) as Record<string, unknown>;
  } catch {
    return syncRes;
  }

  if (hasReceiptSigningFields(data.receipt)) {
    const sigRes = await verifyReceiptSignature(data.receipt);
    if (!sigRes.ok) {
      return {
        ...syncRes,
        valid: false,
        errors: [...syncRes.errors, { field: "receipt", message: sigRes.message }],
      };
    }
  }
  return syncRes;
}
