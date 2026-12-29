import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import {
  evalTpl1Program,
  generateTpl1Dataset,
  parseTpl1Program,
} from "../.test-build/tpl1.js";

const here = dirname(fileURLToPath(import.meta.url));
const fixturePath = resolve(here, "fixtures/tpl1-rust-vectors.json");
const vectors = JSON.parse(readFileSync(fixturePath, "utf8"));

test("SplitMix64 + TPL-1 matches Rust src/dsl.rs bit-for-bit on seed 42 (12 examples)", () => {
  const ts = generateTpl1Dataset(42, 12);
  assert.equal(ts.examples.length, vectors.seed_42.length);
  for (let i = 0; i < vectors.seed_42.length; i++) {
    const rustEx = vectors.seed_42[i];
    const tsEx = ts.examples[i];
    assert.equal(tsEx.id, rustEx.id);
    assert.equal(tsEx.reference_program, rustEx.reference_program);
    assert.deepEqual(tsEx.spec_rules, rustEx.spec_rules);
    assert.deepEqual(tsEx.test_cases, rustEx.test_cases);

    // Re-evaluate every Rust test case using our TS parser/evaluator
    for (const tc of rustEx.test_cases) {
      assert.equal(evalTpl1Program(rustEx.reference_program, tc.input), tc.expected);
    }
  }
});

test("SplitMix64 + TPL-1 matches Rust src/dsl.rs bit-for-bit on seed 2026 (6 examples)", () => {
  const ts = generateTpl1Dataset(2026, 6);
  assert.equal(ts.examples.length, vectors.seed_2026.length);
  for (let i = 0; i < vectors.seed_2026.length; i++) {
    const rustEx = vectors.seed_2026[i];
    const tsEx = ts.examples[i];
    assert.equal(tsEx.id, rustEx.id);
    assert.equal(tsEx.reference_program, rustEx.reference_program);
    assert.deepEqual(tsEx.test_cases, rustEx.test_cases);
  }
});

test("TPL-1 parser rejects malformed programs cleanly", () => {
  assert.throws(() => parseTpl1Program(""), /empty/);
  assert.throws(() => parseTpl1Program("WHEN score >= 50 => TAG ok"), /ELSE/);
  assert.throws(() => parseTpl1Program("WHEN bogus == 1 => TAG ok; ELSE => TAG no"), /unknown field/);
  assert.throws(() => parseTpl1Program("WHEN score >= gold => TAG ok; ELSE => TAG no"), /integer/);
  assert.throws(() => parseTpl1Program("ELSE => TAG no; WHEN score > 1 => TAG yes"), /final/);
  assert.throws(() => parseTpl1Program("WHEN score > 1 => CLAMP 50 10; ELSE => SET 0"), /exceeds/);
});

test("TPL-1 evaluator respects rule ordering, IN lists, and actions", () => {
  const prog =
    "WHEN flagged == true => SET 0; " +
    "WHEN region IN [us,eu] AND score >= 80 => MUL 3; " +
    "WHEN tier != bronze => ADD 10; " +
    "ELSE => CLAMP 20 100";
  assert.equal(
    evalTpl1Program(prog, { flagged: true, region: "us", score: 99, tier: "vip", age: 30, amount: 50 }),
    0
  );
  assert.equal(
    evalTpl1Program(prog, { flagged: false, region: "eu", score: 85, tier: "bronze", age: 22, amount: 40 }),
    120
  );
  assert.equal(
    evalTpl1Program(prog, { flagged: false, region: "cn", score: 10, tier: "gold", age: 22, amount: 40 }),
    50
  );
  assert.equal(
    evalTpl1Program(prog, { flagged: false, region: "jp", score: 10, tier: "bronze", age: 22, amount: 250 }),
    100
  );
});

test("TPL-1 preserves BigInt precision beyond MAX_SAFE_INTEGER and accepts unary +", () => {
  const baseInput = { flagged: false, region: "jp", score: 10, tier: "bronze", age: 22, amount: 10 };
  const bigOut = evalTpl1Program("ELSE => SET 9007199254740993", baseInput);
  assert.equal(bigOut, 9007199254740993n);
  assert.equal(String(bigOut), "9007199254740993");

  const plusOut = evalTpl1Program("ELSE => ADD +5", baseInput);
  assert.equal(plusOut, 15);
  assert.equal(evalTpl1Program("WHEN score >= +10 => MUL +3; ELSE => SET 0", baseInput), 30);
});
