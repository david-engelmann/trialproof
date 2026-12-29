import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { getGateVerdict, recommendModels } from "../.test-build/picker.js";
import { validateRunJson, validateRunJsonAsync } from "../.test-build/validator.js";

const here = dirname(fileURLToPath(import.meta.url));
const bundlePath = resolve(here, "../src/data/generated.json");
const bundle = JSON.parse(readFileSync(bundlePath, "utf8"));
const records = bundle.index.records;
const suiteModels = bundle.suiteSpec.models;

test("Model Picker NEVER recommends non-positive (delta_pts <= 0) runs", () => {
  const vramCaps = [8, 12, 16, 24, 40, 80];
  const regions = ["ALL", "CN", "US", "EU"];
  const licenses = ["ALL", "Apache-2.0", "MIT"];
  const goals = ["malleability", "gain", "err", "low_drift", "speed"];

  for (const maxVramGb of vramCaps) {
    for (const region of regions) {
      for (const license of licenses) {
        for (const goal of goals) {
          const recs = recommendModels(records, suiteModels, {
            maxVramGb,
            region,
            license,
            goal,
          });
          for (const rec of recs) {
            assert.ok(
              rec.entry.record.delta_pts > 0,
              `Expected positive delta_pts for ${rec.entry.id}, got ${rec.entry.record.delta_pts}`
            );
            assert.ok(
              rec.vramGb <= maxVramGb,
              `Expected vramGb <= ${maxVramGb} for ${rec.entry.id}, got ${rec.vramGb}`
            );
          }
          // Promoted runs must always appear before unpromoted runs
          let seenUnpromoted = false;
          for (const rec of recs) {
            if (!rec.isPromoted) seenUnpromoted = true;
            if (seenUnpromoted && rec.isPromoted) {
              assert.fail(`Promoted run ${rec.entry.id} appeared after unpromoted run`);
            }
          }
        }
      }
    }
  }
});

test("Gate verdict classifies promote, KL veto, TV veto, and rejected accurately", () => {
  const byId = new Map(records.map((r) => [r.id, r]));
  assert.equal(getGateVerdict(byId.get("qwen3-8b-klguard_tpl1_novel_dsl_open-v1").record).label, "Promoted");
  assert.equal(getGateVerdict(byId.get("qwen3-8b_tpl1_novel_dsl_standard-v1").record).label, "KL Veto");
  assert.equal(getGateVerdict(byId.get("ministral-3-8b-instruct-2512_tpl1_novel_dsl_standard-v1").record).label, "TV Veto");
  assert.equal(getGateVerdict(byId.get("olmo-3-1025-7b-lr2e5_tpl1_novel_dsl_open-v1").record).label, "Rejected");
  assert.equal(getGateVerdict(byId.get("qwen3-0.6b_text2sql-heldout-r3-dev_durer-v1").record).label, "—");
});

test("Validator accepts all 41 canonical runs and rejects tampered/insecure records", () => {
  for (const er of records) {
    const res = validateRunJson(JSON.stringify(er.record));
    assert.equal(
      res.valid,
      true,
      `Canonical run ${er.id} failed client validator: ${JSON.stringify(res.errors)}`
    );
  }

  const bad = validateRunJson(
    JSON.stringify({
      schema: "trialproof-run-v1",
      suite: "suite-v1",
      model: "x/y",
      task: "tpl1_novel_dsl",
      split: "test",
      n: 100,
      base_accuracy: 0.2,
      cand_accuracy: 0.4,
      delta_pts: 99,
      error_reduction_ratio: 0.25,
      tv_vs_base: 0.5,
      kl_vs_base: 0.01,
      schlieren_diff: { diff_card_url: "http://evil.example/card" },
    })
  );
  assert.equal(bad.valid, false);
  const fields = new Set(bad.errors.map((e) => e.field));
  assert.ok(fields.has("delta_pts"));
  assert.ok(fields.has("tv_vs_base"));
  assert.ok(fields.has("schlieren_diff.diff_card_url"));
});

test("Async validator verifies real Ed25519 receipt and rejects forged receipt", async () => {
  const byId = new Map(records.map((r) => [r.id, r]));
  const realRec = byId.get("qwen3-1.7b_text2sql-final-exam_durer-v1").record;
  const okRes = await validateRunJsonAsync(JSON.stringify(realRec));
  assert.equal(okRes.valid, true, `Expected real receipt valid, got: ${JSON.stringify(okRes.errors)}`);

  const forgedRec = JSON.parse(JSON.stringify(realRec));
  forgedRec.receipt.ring0_signature_hex = "0".repeat(128);
  forgedRec.receipt.merkle_root_hex = "1".repeat(64);
  const badRes = await validateRunJsonAsync(JSON.stringify(forgedRec));
  assert.equal(badRes.valid, false, "Expected forged receipt rejected");
  assert.ok(badRes.errors.some((e) => e.field === "receipt"));

  const missingMeta = JSON.parse(JSON.stringify(realRec));
  delete missingMeta.receipt.committed_version;
  delete missingMeta.receipt.leaf_index;
  const missRes = await validateRunJsonAsync(JSON.stringify(missingMeta));
  assert.equal(missRes.valid, false, "Expected missing receipt metadata rejected");
});
