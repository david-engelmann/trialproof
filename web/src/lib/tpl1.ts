/**
 * Bit-exact TypeScript port of /Users/david/personal/trialproof/src/dsl.rs.
 *
 * Uses BigInt for exact 64-bit unsigned SplitMix64 arithmetic and signed 64-bit
 * saturating integer actions.
 */

export const TPL1_INT_FIELDS = ["score", "age", "amount"] as const;
export const TPL1_STR_FIELDS = ["tier", "region"] as const;
export const TPL1_BOOL_FIELDS = ["flagged"] as const;

export type TplValue = boolean | number | bigint | string;

export type TplOp = "==" | "!=" | ">=" | "<=" | ">" | "<" | " IN ";

export interface TplPredicate {
  field: string;
  op: TplOp;
  values: TplValue[];
}

export type TplAction =
  | { kind: "SET"; value: TplValue }
  | { kind: "ADD"; delta: bigint }
  | { kind: "MUL"; factor: bigint }
  | { kind: "CLAMP"; lo: bigint; hi: bigint }
  | { kind: "TAG"; label: string };

export interface TplRule {
  preds: TplPredicate[];
  action: TplAction;
}

export interface TplProgram {
  rules: TplRule[];
  fallback: TplAction;
}

export interface TplTestCase {
  input: Record<string, TplValue>;
  expected: TplValue;
}

export interface TplExample {
  id: string;
  task: string;
  prompt: string;
  spec_rules: string[];
  test_cases: TplTestCase[];
  reference_program: string;
}

export interface TplDataset {
  schema: string;
  language: string;
  seed: number;
  count: number;
  examples: TplExample[];
}

const MASK64 = 0xffff_ffff_ffff_ffffn;
const I64_MIN = -9223372036854775808n;
const I64_MAX = 9223372036854775807n;
const MIN_SAFE_BIG = BigInt(Number.MIN_SAFE_INTEGER);
const MAX_SAFE_BIG = BigInt(Number.MAX_SAFE_INTEGER);
const I64_RE = /^[+-]?\d+$/;
const IDENT_RE = /^[A-Za-z0-9_-]+$/;

function isTplInt(v: TplValue): v is number | bigint {
  return (typeof v === "number" && Number.isInteger(v)) || typeof v === "bigint";
}

function parseI64(raw: string): bigint | null {
  if (!I64_RE.test(raw)) return null;
  try {
    const v = BigInt(raw);
    if (v < I64_MIN || v > I64_MAX) return null;
    return v;
  } catch {
    return null;
  }
}

function clampI64(v: bigint): bigint {
  if (v < I64_MIN) return I64_MIN;
  if (v > I64_MAX) return I64_MAX;
  return v;
}

function toTplInt(v: bigint): number | bigint {
  return v >= MIN_SAFE_BIG && v <= MAX_SAFE_BIG ? Number(v) : v;
}

function splitOnce(str: string, sep: string): [string, string] | null {
  const idx = str.indexOf(sep);
  if (idx === -1) return null;
  return [str.slice(0, idx), str.slice(idx + sep.length)];
}

function parseScalar(raw: string): TplValue {
  const t = raw.trim();
  if (!t) {
    throw new Error("empty value literal");
  }
  const low = t.toLowerCase();
  if (low === "true") return true;
  if (low === "false") return false;
  const intVal = parseI64(t);
  if (intVal !== null) return toTplInt(intVal);

  let unquoted = t;
  if (
    (t.startsWith('"') && t.endsWith('"') && t.length >= 2) ||
    (t.startsWith("'") && t.endsWith("'") && t.length >= 2)
  ) {
    unquoted = t.slice(1, -1);
  }
  if (!unquoted) {
    throw new Error("empty string literal");
  }
  if (!IDENT_RE.test(unquoted)) {
    throw new Error(`invalid characters in literal '${t}'`);
  }
  return unquoted;
}

function parseList(raw: string): TplValue[] {
  const t = raw.trim();
  if (!t.startsWith("[") || !t.endsWith("]")) {
    throw new Error(`IN operator expects bracketed list '[a,b]', got '${raw}'`);
  }
  const inner = t.slice(1, -1);
  const vals: TplValue[] = [];
  for (const part of inner.split(",")) {
    const p = part.trim();
    if (!p) continue;
    vals.push(parseScalar(p));
  }
  if (vals.length === 0) {
    throw new Error("IN list cannot be empty");
  }
  return vals;
}

function isKnownField(field: string): boolean {
  return (
    (TPL1_INT_FIELDS as readonly string[]).includes(field) ||
    (TPL1_STR_FIELDS as readonly string[]).includes(field) ||
    (TPL1_BOOL_FIELDS as readonly string[]).includes(field)
  );
}

function parsePredicate(raw: string): TplPredicate {
  const t = raw.trim();
  const ops: TplOp[] = [">=", "<=", "==", "!=", ">", "<", " IN "];
  for (const tok of ops) {
    const pair = splitOnce(t, tok);
    if (!pair) continue;
    const field = pair[0].trim();
    const rhs = pair[1];
    if (!field) {
      throw new Error(`missing field name in predicate '${t}'`);
    }
    if (!isKnownField(field)) {
      throw new Error(`unknown field '${field}' in predicate '${t}'`);
    }
    const values = tok === " IN " ? parseList(rhs) : [parseScalar(rhs)];
    if (tok === ">=" || tok === "<=" || tok === ">" || tok === "<") {
      if (!isTplInt(values[0])) {
        throw new Error(`ordering operator '${tok}' requires integer operand in '${t}'`);
      }
    }
    return { field, op: tok, values };
  }
  throw new Error(
    `invalid predicate '${t}': expected field op value (==, !=, >=, <=, >, <, IN)`
  );
}

function parseAction(raw: string): TplAction {
  const t = raw.trim();
  const parts = t.split(/\s+/).filter(Boolean);
  if (parts.length === 0) {
    throw new Error("empty action after '=>'");
  }
  const kw = parts[0].toUpperCase();
  switch (kw) {
    case "SET": {
      if (parts.length !== 2) {
        throw new Error(`SET expects 1 argument, got '${t}'`);
      }
      return { kind: "SET", value: parseScalar(parts[1]) };
    }
    case "ADD": {
      if (parts.length !== 2) {
        throw new Error(`ADD expects 1 integer argument, got '${t}'`);
      }
      const n = parseI64(parts[1]);
      if (n === null) {
        throw new Error(`ADD expects integer, got '${parts[1]}'`);
      }
      return { kind: "ADD", delta: n };
    }
    case "MUL": {
      if (parts.length !== 2) {
        throw new Error(`MUL expects 1 integer argument, got '${t}'`);
      }
      const n = parseI64(parts[1]);
      if (n === null) {
        throw new Error(`MUL expects integer, got '${parts[1]}'`);
      }
      return { kind: "MUL", factor: n };
    }
    case "CLAMP": {
      if (parts.length !== 3) {
        throw new Error(`CLAMP expects 2 integer arguments, got '${t}'`);
      }
      const lo = parseI64(parts[1]);
      if (lo === null) {
        throw new Error(`CLAMP min must be integer, got '${parts[1]}'`);
      }
      const hi = parseI64(parts[2]);
      if (hi === null) {
        throw new Error(`CLAMP max must be integer, got '${parts[2]}'`);
      }
      if (lo > hi) {
        throw new Error(`CLAMP min (${lo}) exceeds max (${hi})`);
      }
      return { kind: "CLAMP", lo, hi };
    }
    case "TAG": {
      if (parts.length !== 2) {
        throw new Error(`TAG expects 1 label argument, got '${t}'`);
      }
      const val = parseScalar(parts[1]);
      if (typeof val !== "string") {
        throw new Error(`TAG expects string label, got ${val}`);
      }
      return { kind: "TAG", label: val };
    }
    default:
      throw new Error(
        `unknown action '${kw}': expected SET, ADD, MUL, CLAMP, or TAG`
      );
  }
}

export function parseTpl1Program(source: string): TplProgram {
  let cleaned = source.trim();
  while (cleaned.endsWith(";")) {
    cleaned = cleaned.slice(0, -1);
  }
  if (!cleaned) {
    throw new Error("empty TPL-1 program");
  }

  const rules: TplRule[] = [];
  let fallback: TplAction | null = null;

  for (const rawStmt of cleaned.split(";")) {
    const stmt = rawStmt.trim();
    if (!stmt) continue;
    if (fallback !== null) {
      throw new Error("ELSE rule must be the final clause in TPL-1");
    }
    const pair = splitOnce(stmt, "=>");
    if (!pair) {
      throw new Error(`missing '=>' in clause '${stmt}'`);
    }
    const head = pair[0].trim();
    const action = parseAction(pair[1]);
    if (head.toLowerCase() === "else") {
      fallback = action;
      continue;
    }
    let cond: string;
    if (head.startsWith("WHEN ")) {
      cond = head.slice(5);
    } else if (head.startsWith("when ")) {
      cond = head.slice(5);
    } else {
      throw new Error(`clause must start with 'WHEN ' or 'ELSE': '${stmt}'`);
    }
    const preds = cond.split(" AND ").map((rawPred) => parsePredicate(rawPred));
    if (preds.length === 0) {
      throw new Error(`empty WHEN condition in clause '${stmt}'`);
    }
    rules.push({ preds, action });
  }

  if (fallback === null) {
    throw new Error("TPL-1 program must end with 'ELSE => <action>'");
  }
  return { rules, fallback };
}

function valuesEqual(a: TplValue, b: TplValue): boolean {
  if (isTplInt(a) && isTplInt(b)) {
    return BigInt(a) === BigInt(b);
  }
  return typeof a === typeof b && a === b;
}

function evalPredicate(pred: TplPredicate, input: Record<string, TplValue>): boolean {
  if (!Object.prototype.hasOwnProperty.call(input, pred.field)) {
    throw new Error(`missing input field '${pred.field}'`);
  }
  const val = input[pred.field];
  switch (pred.op) {
    case "==":
      return valuesEqual(val, pred.values[0]);
    case "!=":
      return !valuesEqual(val, pred.values[0]);
    case " IN ":
      return pred.values.some((v) => valuesEqual(v, val));
    case ">=":
    case "<=":
    case ">":
    case "<": {
      if (!isTplInt(val) || !isTplInt(pred.values[0])) {
        throw new Error(
          `type error: field '${pred.field}' is not an integer for ordering comparison`
        );
      }
      const a = BigInt(val);
      const b = BigInt(pred.values[0]);
      if (pred.op === ">=") return a >= b;
      if (pred.op === "<=") return a <= b;
      if (pred.op === ">") return a > b;
      return a < b;
    }
  }
}

function evalAction(action: TplAction, input: Record<string, TplValue>): TplValue {
  switch (action.kind) {
    case "SET":
      return action.value;
    case "TAG":
      return action.label;
    case "ADD": {
      const a = input.amount;
      if (!isTplInt(a)) {
        throw new Error("ADD requires integer input field 'amount'");
      }
      return toTplInt(clampI64(BigInt(a) + action.delta));
    }
    case "MUL": {
      const a = input.amount;
      if (!isTplInt(a)) {
        throw new Error("MUL requires integer input field 'amount'");
      }
      return toTplInt(clampI64(BigInt(a) * action.factor));
    }
    case "CLAMP": {
      const a = input.amount;
      if (!isTplInt(a)) {
        throw new Error("CLAMP requires integer input field 'amount'");
      }
      const ab = BigInt(a);
      if (ab < action.lo) return toTplInt(action.lo);
      if (ab > action.hi) return toTplInt(action.hi);
      return toTplInt(ab);
    }
  }
}

export function evalTpl1Ast(
  ast: TplProgram,
  input: Record<string, TplValue>
): { value: TplValue; matchedRuleIndex: number } {
  for (let i = 0; i < ast.rules.length; i++) {
    const rule = ast.rules[i];
    if (rule.preds.every((pred) => evalPredicate(pred, input))) {
      return { value: evalAction(rule.action, input), matchedRuleIndex: i };
    }
  }
  return { value: evalAction(ast.fallback, input), matchedRuleIndex: -1 };
}

export function evalTpl1Program(
  source: string,
  input: Record<string, TplValue>
): TplValue {
  const ast = parseTpl1Program(source);
  return evalTpl1Ast(ast, input).value;
}

/** Exact 64-bit SplitMix64 PRNG matching src/dsl.rs bit-for-bit. */
export class SplitMix64 {
  private state: bigint;

  constructor(seed: bigint | number) {
    this.state = BigInt(seed) & MASK64;
  }

  nextU64(): bigint {
    this.state = (this.state + 0x9e3779b97f4a7c15n) & MASK64;
    let z = this.state;
    z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK64;
    z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK64;
    return (z ^ (z >> 31n)) & MASK64;
  }

  range(lo: number, hiExcl: number): number {
    const span = BigInt(hiExcl - lo);
    return lo + Number(this.nextU64() % span);
  }

  pick<T>(items: readonly T[]): T {
    const idx = Number(this.nextU64() % BigInt(items.length));
    return items[idx];
  }
}

export function generateTpl1Dataset(seed: number | bigint, count: number): TplDataset {
  const seedBig = BigInt(seed) & MASK64;
  const seedStr = seedBig.toString();
  const tiers = ["bronze", "silver", "gold", "vip"] as const;
  const regions = ["us", "eu", "cn", "jp"] as const;
  const labels = ["allow", "review", "deny", "fast", "hold", "esc"] as const;
  const rng = new SplitMix64(seedBig);
  const examples: TplExample[] = [];

  for (let idx = 0; idx < count; idx++) {
    const mode = Number(rng.nextU64() % 2n);
    const scoreHi = rng.range(60, 92);
    const scoreLo = rng.range(20, 55);
    const ageCut = rng.range(18, 45);
    const r1 = rng.pick(regions);
    const r2 = rng.pick(regions);
    const t1 = rng.pick(tiers);
    const flagVal = (rng.nextU64() % 2n) === 1n;

    let referenceProgram: string;
    let specRules: string[];

    if (mode === 0) {
      const addV = rng.range(5, 40);
      const mulV = rng.range(2, 5);
      const lo = rng.range(10, 60);
      const hi = rng.range(180, 400);
      referenceProgram =
        `WHEN flagged == true => SET 0; ` +
        `WHEN score >= ${scoreHi} AND tier == ${t1} => MUL ${mulV}; ` +
        `WHEN region IN [${r1},${r2}] AND age >= ${ageCut} => ADD ${addV}; ` +
        `ELSE => CLAMP ${lo} ${hi}`;
      specRules = [
        "Rule 1: if flagged is true, return 0.",
        `Rule 2: else if score >= ${scoreHi} and tier is ${t1}, return amount * ${mulV}.`,
        `Rule 3: else if region is ${r1} or ${r2} and age >= ${ageCut}, return amount + ${addV}.`,
        `Rule 4 (fallback): otherwise clamp amount into [${lo}, ${hi}].`,
      ];
    } else {
      const l1 = rng.pick(labels);
      const l2 = rng.pick(labels);
      const l3 = rng.pick(labels);
      const lf = rng.pick(labels);
      const flagStr = flagVal ? "true" : "false";
      referenceProgram =
        `WHEN flagged == ${flagStr} AND score < ${scoreLo} => TAG ${l1}; ` +
        `WHEN tier == ${t1} AND score >= ${scoreHi} => TAG ${l2}; ` +
        `WHEN region IN [${r1},${r2}] => TAG ${l3}; ` +
        `ELSE => TAG ${lf}`;
      specRules = [
        `Rule 1: if flagged is ${flagStr} and score < ${scoreLo}, output tag '${l1}'.`,
        `Rule 2: else if tier is ${t1} and score >= ${scoreHi}, output tag '${l2}'.`,
        `Rule 3: else if region is ${r1} or ${r2}, output tag '${l3}'.`,
        `Rule 4 (fallback): otherwise output tag '${lf}'.`,
      ];
    }

    const testCases: TplTestCase[] = [];
    for (let tc = 0; tc < 5; tc++) {
      const score = rng.range(0, 101);
      const age = rng.range(16, 70);
      const amount = rng.range(0, 501);
      const tier = rng.pick(tiers);
      const region = rng.pick(regions);
      const flagged = (rng.nextU64() % 2n) === 1n;
      const input: Record<string, TplValue> = {
        age,
        amount,
        flagged,
        region,
        score,
        tier,
      };
      const expected = evalTpl1Program(referenceProgram, input);
      testCases.push({ input, expected });
    }

    const prompt =
      `Write a single-line TPL-1 policy program implementing these rules in order:\n` +
      `${specRules.join("\n")}\n` +
      `Syntax: WHEN <pred> [AND <pred>]* => <action>; ...; ELSE => <action>\n` +
      `Fields: score (int), age (int), amount (int), tier (str), region (str), flagged (bool).\n` +
      `Ops: ==, !=, >=, <=, >, <, IN [a,b]. Actions: SET v | ADD n | MUL n | CLAMP lo hi | TAG label.`;

    examples.push({
      id: `tpl1-${seedStr}-${String(idx).padStart(4, "0")}`,
      task: "tpl1_novel_dsl",
      prompt,
      spec_rules: specRules,
      test_cases: testCases,
      reference_program: referenceProgram,
    });
  }

  return {
    schema: "tpl1-dataset-v1",
    language: "TPL-1",
    seed: Number(seedBig),
    count,
    examples,
  };
}
