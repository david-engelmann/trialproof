//! `TPL-1` (Trialproof Policy Language v1): deterministic, zero-contamination
//! procedural policy DSL with parser, evaluator, and seeded dataset generator.
//!
//! Grammar (ordered rules separated by `;`, required trailing `ELSE` fallback):
//! ```text
//! program := rule (";" rule)* ";" "ELSE" "=>" action
//! rule    := "WHEN" pred ("AND" pred)* "=>" action
//! pred    := field op value
//! op      := "==" | "!=" | ">=" | "<=" | ">" | "<" | "IN"
//! value   := int | bool | string | "[" elem ("," elem)* "]"
//! action  := "SET" (int|bool|string) | "ADD" int | "MUL" int | "CLAMP" int int | "TAG" string
//! ```

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Canonical record fields supported by `TPL-1`.
pub const TPL1_INT_FIELDS: [&str; 3] = ["score", "age", "amount"];
pub const TPL1_STR_FIELDS: [&str; 2] = ["tier", "region"];
pub const TPL1_BOOL_FIELDS: [&str; 1] = ["flagged"];

/// Typed value in `TPL-1`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TplValue {
    Bool(bool),
    Int(i64),
    Str(String),
}

impl fmt::Display for TplValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(b) => write!(f, "{b}"),
            Self::Int(n) => write!(f, "{n}"),
            Self::Str(s) => write!(f, "{s}"),
        }
    }
}

/// Comparison operators in `TPL-1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TplOp {
    Eq,
    Ne,
    Ge,
    Le,
    Gt,
    Lt,
    In,
}

/// Single predicate `field op value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TplPredicate {
    pub field: String,
    pub op: TplOp,
    pub values: Vec<TplValue>,
}

/// Action executed by the first matching rule (or `ELSE` fallback).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TplAction {
    Set(TplValue),
    Add(i64),
    Mul(i64),
    Clamp(i64, i64),
    Tag(String),
}

/// Single `WHEN ... => ...` rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TplRule {
    pub preds: Vec<TplPredicate>,
    pub action: TplAction,
}

/// Parsed `TPL-1` program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TplProgram {
    pub rules: Vec<TplRule>,
    pub fallback: TplAction,
}

/// Input case for `TPL-1` evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TplTestCase {
    pub input: BTreeMap<String, TplValue>,
    pub expected: TplValue,
}

/// Generated zero-contamination `TPL-1` benchmark example.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TplExample {
    pub id: String,
    pub task: String,
    pub prompt: String,
    pub spec_rules: Vec<String>,
    pub test_cases: Vec<TplTestCase>,
    pub reference_program: String,
}

/// Complete sealed `TPL-1` dataset with SHA-256 manifest digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TplDataset {
    pub schema: String,
    pub language: String,
    pub seed: u64,
    pub count: usize,
    pub manifest_sha256: String,
    pub examples: Vec<TplExample>,
}

fn parse_scalar(raw: &str) -> Result<TplValue, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Err("empty value literal".to_string());
    }
    if t.eq_ignore_ascii_case("true") {
        return Ok(TplValue::Bool(true));
    }
    if t.eq_ignore_ascii_case("false") {
        return Ok(TplValue::Bool(false));
    }
    if let Ok(n) = t.parse::<i64>() {
        return Ok(TplValue::Int(n));
    }
    let unquoted = t
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| t.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(t);
    if unquoted.is_empty() {
        return Err("empty string literal".to_string());
    }
    if !unquoted
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(format!("invalid characters in literal '{t}'"));
    }
    Ok(TplValue::Str(unquoted.to_string()))
}

fn parse_list(raw: &str) -> Result<Vec<TplValue>, String> {
    let inner = raw
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| format!("IN operator expects bracketed list '[a,b]', got '{raw}'"))?;
    let mut vals = Vec::new();
    for part in inner.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        vals.push(parse_scalar(p)?);
    }
    if vals.is_empty() {
        return Err("IN list cannot be empty".to_string());
    }
    Ok(vals)
}

fn parse_predicate(raw: &str) -> Result<TplPredicate, String> {
    let t = raw.trim();
    let ops = [
        (">=", TplOp::Ge),
        ("<=", TplOp::Le),
        ("==", TplOp::Eq),
        ("!=", TplOp::Ne),
        (">", TplOp::Gt),
        ("<", TplOp::Lt),
        (" IN ", TplOp::In),
    ];
    for (tok, op) in ops {
        if let Some((lhs, rhs)) = t.split_once(tok) {
            let field = lhs.trim().to_string();
            if field.is_empty() {
                return Err(format!("missing field name in predicate '{t}'"));
            }
            if !TPL1_INT_FIELDS.contains(&field.as_str())
                && !TPL1_STR_FIELDS.contains(&field.as_str())
                && !TPL1_BOOL_FIELDS.contains(&field.as_str())
            {
                return Err(format!("unknown field '{field}' in predicate '{t}'"));
            }
            let values = if op == TplOp::In {
                parse_list(rhs)?
            } else {
                vec![parse_scalar(rhs)?]
            };
            if matches!(op, TplOp::Ge | TplOp::Le | TplOp::Gt | TplOp::Lt)
                && !matches!(values.first(), Some(TplValue::Int(_)))
            {
                return Err(format!(
                    "ordering operator '{tok}' requires integer operand in '{t}'"
                ));
            }
            return Ok(TplPredicate { field, op, values });
        }
    }
    Err(format!(
        "invalid predicate '{t}': expected field op value (==, !=, >=, <=, >, <, IN)"
    ))
}

fn parse_action(raw: &str) -> Result<TplAction, String> {
    let t = raw.trim();
    let parts: Vec<&str> = t.split_whitespace().collect();
    if parts.is_empty() {
        return Err("empty action after '=>'".to_string());
    }
    match parts[0].to_ascii_uppercase().as_str() {
        "SET" => {
            if parts.len() != 2 {
                return Err(format!("SET expects 1 argument, got '{t}'"));
            }
            Ok(TplAction::Set(parse_scalar(parts[1])?))
        }
        "ADD" => {
            if parts.len() != 2 {
                return Err(format!("ADD expects 1 integer argument, got '{t}'"));
            }
            let n = parts[1]
                .parse::<i64>()
                .map_err(|_| format!("ADD expects integer, got '{}'", parts[1]))?;
            Ok(TplAction::Add(n))
        }
        "MUL" => {
            if parts.len() != 2 {
                return Err(format!("MUL expects 1 integer argument, got '{t}'"));
            }
            let n = parts[1]
                .parse::<i64>()
                .map_err(|_| format!("MUL expects integer, got '{}'", parts[1]))?;
            Ok(TplAction::Mul(n))
        }
        "CLAMP" => {
            if parts.len() != 3 {
                return Err(format!("CLAMP expects 2 integer arguments, got '{t}'"));
            }
            let lo = parts[1]
                .parse::<i64>()
                .map_err(|_| format!("CLAMP min must be integer, got '{}'", parts[1]))?;
            let hi = parts[2]
                .parse::<i64>()
                .map_err(|_| format!("CLAMP max must be integer, got '{}'", parts[2]))?;
            if lo > hi {
                return Err(format!("CLAMP min ({lo}) exceeds max ({hi})"));
            }
            Ok(TplAction::Clamp(lo, hi))
        }
        "TAG" => {
            if parts.len() != 2 {
                return Err(format!("TAG expects 1 label argument, got '{t}'"));
            }
            match parse_scalar(parts[1])? {
                TplValue::Str(s) => Ok(TplAction::Tag(s)),
                other => Err(format!("TAG expects string label, got {other}")),
            }
        }
        other => Err(format!(
            "unknown action '{other}': expected SET, ADD, MUL, CLAMP, or TAG"
        )),
    }
}

/// Parse a `TPL-1` program string into an AST.
pub fn parse_tpl1_program(source: &str) -> Result<TplProgram, String> {
    let cleaned = source.trim().trim_end_matches(';');
    if cleaned.is_empty() {
        return Err("empty TPL-1 program".to_string());
    }
    let mut rules = Vec::new();
    let mut fallback: Option<TplAction> = None;

    for raw_stmt in cleaned.split(';') {
        let stmt = raw_stmt.trim();
        if stmt.is_empty() {
            continue;
        }
        if fallback.is_some() {
            return Err("ELSE rule must be the final clause in TPL-1".to_string());
        }
        let (lhs, rhs) = stmt
            .split_once("=>")
            .ok_or_else(|| format!("missing '=>' in clause '{stmt}'"))?;
        let head = lhs.trim();
        let action = parse_action(rhs)?;
        if head.eq_ignore_ascii_case("ELSE") {
            fallback = Some(action);
            continue;
        }
        let cond = head
            .strip_prefix("WHEN ")
            .or_else(|| head.strip_prefix("when "))
            .ok_or_else(|| format!("clause must start with 'WHEN ' or 'ELSE': '{stmt}'"))?;
        let mut preds = Vec::new();
        for raw_pred in cond.split(" AND ") {
            preds.push(parse_predicate(raw_pred)?);
        }
        if preds.is_empty() {
            return Err(format!("empty WHEN condition in clause '{stmt}'"));
        }
        rules.push(TplRule { preds, action });
    }

    let fallback =
        fallback.ok_or_else(|| "TPL-1 program must end with 'ELSE => <action>'".to_string())?;
    Ok(TplProgram { rules, fallback })
}

fn eval_predicate(pred: &TplPredicate, input: &BTreeMap<String, TplValue>) -> Result<bool, String> {
    let val = input
        .get(&pred.field)
        .ok_or_else(|| format!("missing input field '{}'", pred.field))?;
    match pred.op {
        TplOp::Eq => Ok(val == &pred.values[0]),
        TplOp::Ne => Ok(val != &pred.values[0]),
        TplOp::In => Ok(pred.values.iter().any(|v| v == val)),
        TplOp::Ge | TplOp::Le | TplOp::Gt | TplOp::Lt => match (val, &pred.values[0]) {
            (TplValue::Int(a), TplValue::Int(b)) => Ok(match pred.op {
                TplOp::Ge => a >= b,
                TplOp::Le => a <= b,
                TplOp::Gt => a > b,
                TplOp::Lt => a < b,
                _ => unreachable!(),
            }),
            _ => Err(format!(
                "type error: field '{}' is not an integer for ordering comparison",
                pred.field
            )),
        },
    }
}

fn eval_action(action: &TplAction, input: &BTreeMap<String, TplValue>) -> Result<TplValue, String> {
    match action {
        TplAction::Set(v) => Ok(v.clone()),
        TplAction::Tag(label) => Ok(TplValue::Str(label.clone())),
        TplAction::Add(delta) => match input.get("amount") {
            Some(TplValue::Int(a)) => Ok(TplValue::Int(a.saturating_add(*delta))),
            _ => Err("ADD requires integer input field 'amount'".to_string()),
        },
        TplAction::Mul(factor) => match input.get("amount") {
            Some(TplValue::Int(a)) => Ok(TplValue::Int(a.saturating_mul(*factor))),
            _ => Err("MUL requires integer input field 'amount'".to_string()),
        },
        TplAction::Clamp(lo, hi) => match input.get("amount") {
            Some(TplValue::Int(a)) => Ok(TplValue::Int((*a).clamp(*lo, *hi))),
            _ => Err("CLAMP requires integer input field 'amount'".to_string()),
        },
    }
}

/// Parse and evaluate a `TPL-1` program on a single typed record.
pub fn eval_tpl1_program(
    source: &str,
    input: &BTreeMap<String, TplValue>,
) -> Result<TplValue, String> {
    let ast = parse_tpl1_program(source)?;
    for rule in &ast.rules {
        let mut all_match = true;
        for pred in &rule.preds {
            if !eval_predicate(pred, input)? {
                all_match = false;
                break;
            }
        }
        if all_match {
            return eval_action(&rule.action, input);
        }
    }
    eval_action(&ast.fallback, input)
}

/// Deterministic SplitMix64 PRNG (identical output on Rust and Python).
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn range(&mut self, lo: i64, hi_excl: i64) -> i64 {
        let span = (hi_excl - lo) as u64;
        lo + (self.next_u64() % span) as i64
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let idx = (self.next_u64() as usize) % items.len();
        &items[idx]
    }
}

/// Generate a deterministic, zero-contamination `TPL-1` dataset with SHA-256 manifest.
///
/// Uses the exact same SplitMix64 constants mirrored in `durer/tasks/tpl1_dsl.py`.
pub fn generate_tpl1_dataset(seed: u64, count: usize) -> TplDataset {
    let tiers = ["bronze", "silver", "gold", "vip"];
    let regions = ["us", "eu", "cn", "jp"];
    let labels = ["allow", "review", "deny", "fast", "hold", "esc"];
    let mut rng = SplitMix64::new(seed);
    let mut examples = Vec::with_capacity(count);

    for idx in 0..count {
        let mode = rng.next_u64() % 2; // 0 = numeric amount policy, 1 = classification tag policy
        let score_hi = rng.range(60, 92);
        let score_lo = rng.range(20, 55);
        let age_cut = rng.range(18, 45);
        let r1 = *rng.pick(&regions);
        let r2 = *rng.pick(&regions);
        let t1 = *rng.pick(&tiers);
        let flag_val = (rng.next_u64() % 2) == 1;

        let (reference_program, spec_rules) = if mode == 0 {
            let add_v = rng.range(5, 40);
            let mul_v = rng.range(2, 5);
            let lo = rng.range(10, 60);
            let hi = rng.range(180, 400);
            let prog = format!(
                "WHEN flagged == true => SET 0; \
                 WHEN score >= {score_hi} AND tier == {t1} => MUL {mul_v}; \
                 WHEN region IN [{r1},{r2}] AND age >= {age_cut} => ADD {add_v}; \
                 ELSE => CLAMP {lo} {hi}"
            );
            let spec = vec![
                "Rule 1: if flagged is true, return 0.".to_string(),
                format!(
                    "Rule 2: else if score >= {score_hi} and tier is {t1}, return amount * {mul_v}."
                ),
                format!(
                    "Rule 3: else if region is {r1} or {r2} and age >= {age_cut}, return amount + {add_v}."
                ),
                format!("Rule 4 (fallback): otherwise clamp amount into [{lo}, {hi}]."),
            ];
            (prog, spec)
        } else {
            let l1 = *rng.pick(&labels);
            let l2 = *rng.pick(&labels);
            let l3 = *rng.pick(&labels);
            let lf = *rng.pick(&labels);
            let flag_str = if flag_val { "true" } else { "false" };
            let prog = format!(
                "WHEN flagged == {flag_str} AND score < {score_lo} => TAG {l1}; \
                 WHEN tier == {t1} AND score >= {score_hi} => TAG {l2}; \
                 WHEN region IN [{r1},{r2}] => TAG {l3}; \
                 ELSE => TAG {lf}"
            );
            let spec = vec![
                format!(
                    "Rule 1: if flagged is {flag_str} and score < {score_lo}, output tag '{l1}'."
                ),
                format!("Rule 2: else if tier is {t1} and score >= {score_hi}, output tag '{l2}'."),
                format!("Rule 3: else if region is {r1} or {r2}, output tag '{l3}'."),
                format!("Rule 4 (fallback): otherwise output tag '{lf}'."),
            ];
            (prog, spec)
        };

        let mut test_cases = Vec::with_capacity(5);
        for _ in 0..5 {
            let mut input = BTreeMap::new();
            input.insert("score".to_string(), TplValue::Int(rng.range(0, 101)));
            input.insert("age".to_string(), TplValue::Int(rng.range(16, 70)));
            input.insert("amount".to_string(), TplValue::Int(rng.range(0, 501)));
            input.insert(
                "tier".to_string(),
                TplValue::Str((*rng.pick(&tiers)).to_string()),
            );
            input.insert(
                "region".to_string(),
                TplValue::Str((*rng.pick(&regions)).to_string()),
            );
            input.insert(
                "flagged".to_string(),
                TplValue::Bool((rng.next_u64() % 2) == 1),
            );
            let expected =
                eval_tpl1_program(&reference_program, &input).expect("generated program is valid");
            test_cases.push(TplTestCase { input, expected });
        }

        let prompt = format!(
            "Write a single-line TPL-1 policy program implementing these rules in order:\n{}\n\
             Syntax: WHEN <pred> [AND <pred>]* => <action>; ...; ELSE => <action>\n\
             Fields: score (int), age (int), amount (int), tier (str), region (str), flagged (bool).\n\
             Ops: ==, !=, >=, <=, >, <, IN [a,b]. Actions: SET v | ADD n | MUL n | CLAMP lo hi | TAG label.",
            spec_rules.join("\n")
        );

        examples.push(TplExample {
            id: format!("tpl1-{seed}-{idx:04}"),
            task: "tpl1_novel_dsl".to_string(),
            prompt,
            spec_rules,
            test_cases,
            reference_program,
        });
    }

    let manifest_bytes = serde_json::to_vec(&examples).expect("serialize examples");
    let mut hasher = Sha256::new();
    hasher.update(&manifest_bytes);
    let manifest_sha256 = hex::encode(hasher.finalize());

    TplDataset {
        schema: "tpl1-dataset-v1".to_string(),
        language: "TPL-1".to_string(),
        seed,
        count,
        manifest_sha256,
        examples,
    }
}

fn make_tpl1_input(
    score: i64,
    age: i64,
    amount: i64,
    tier: &str,
    region: &str,
    flagged: bool,
) -> BTreeMap<String, TplValue> {
    let mut input = BTreeMap::new();
    input.insert("age".to_string(), TplValue::Int(age));
    input.insert("amount".to_string(), TplValue::Int(amount));
    input.insert("flagged".to_string(), TplValue::Bool(flagged));
    input.insert("region".to_string(), TplValue::Str(region.to_string()));
    input.insert("score".to_string(), TplValue::Int(score));
    input.insert("tier".to_string(), TplValue::Str(tier.to_string()));
    input
}

/// Generate branch-and-boundary-covering `tpl1-v2` examples and their SHA-256 manifest.
///
/// Uses the same `SplitMix64` program draw as `generate_tpl1_dataset` (`tpl1-v1`) with
/// the repository's canonical domain constants (`tiers`, `regions`, `labels`), but:
/// - Draws 4 distinct labels without replacement for tag programs.
/// - Picks deterministic test cases that reach every rule, the `ELSE` fallback, and both
///   sides of every threshold boundary (10 cases for numeric programs, 9 cases for tag programs).
/// - Guarantees 0 of 1-rule-deleted programs pass.
pub fn generate_tpl1_v2_examples(seed: u64, count: usize) -> (Vec<TplExample>, String) {
    let tiers = ["bronze", "silver", "gold", "vip"];
    let regions = ["us", "eu", "cn", "jp"];
    let labels = ["allow", "review", "deny", "fast", "hold", "esc"];
    let mut rng = SplitMix64::new(seed);
    let mut examples = Vec::with_capacity(count);

    for idx in 0..count {
        let mode = rng.next_u64() % 2; // 0 = numeric amount policy, 1 = classification tag policy
        let score_hi = rng.range(60, 92);
        let score_lo = rng.range(20, 55);
        let age_cut = rng.range(18, 45);
        let r1 = *rng.pick(&regions);
        let r2 = *rng.pick(&regions);
        let t1 = *rng.pick(&tiers);
        let flag_val = (rng.next_u64() % 2) == 1;

        let non_t1 = *tiers
            .iter()
            .find(|&&t| t != t1)
            .expect("tiers has at least 2 elements");
        let non_r = *regions
            .iter()
            .find(|&&r| r != r1 && r != r2)
            .expect("regions has at least 3 elements");

        let (reference_program, spec_rules, raw_inputs) = if mode == 0 {
            let add_v = rng.range(5, 40);
            let mul_v = rng.range(2, 5);
            let lo = rng.range(10, 60);
            let hi = rng.range(180, 400);
            let prog = format!(
                "WHEN flagged == true => SET 0; \
                 WHEN score >= {score_hi} AND tier == {t1} => MUL {mul_v}; \
                 WHEN region IN [{r1},{r2}] AND age >= {age_cut} => ADD {add_v}; \
                 ELSE => CLAMP {lo} {hi}"
            );
            let spec = vec![
                "Rule 1: if flagged is true, return 0.".to_string(),
                format!(
                    "Rule 2: else if score >= {score_hi} and tier is {t1}, return amount * {mul_v}."
                ),
                format!(
                    "Rule 3: else if region is {r1} or {r2} and age >= {age_cut}, return amount + {add_v}."
                ),
                format!("Rule 4 (fallback): otherwise clamp amount into [{lo}, {hi}]."),
            ];
            let all_distinct = |a: i64| -> bool {
                let vals = [0, a * mul_v, a + add_v, a.clamp(lo, hi)];
                vals[0] != vals[1]
                    && vals[0] != vals[2]
                    && vals[0] != vals[3]
                    && vals[1] != vals[2]
                    && vals[1] != vals[3]
                    && vals[2] != vals[3]
            };
            let amt_base = if all_distinct(100) {
                100
            } else {
                (17..=500)
                    .find(|&a| all_distinct(a))
                    .expect("exists distinct amt_base in 17..=500")
            };
            let inputs = vec![
                // 1. Rule 1 hit (would fall through to Rule 2 if Rule 1 omitted)
                make_tpl1_input(score_hi, age_cut, amt_base, t1, r1, true),
                // 2. Rule 2 hit (would fall through to Rule 3 if Rule 2 omitted)
                make_tpl1_input(score_hi, age_cut, amt_base, t1, r1, false),
                // 3. score_hi - 1 boundary (ELSE)
                make_tpl1_input(score_hi - 1, age_cut - 1, amt_base, t1, non_r, false),
                // 4. wrong tier for Rule 2 (ELSE)
                make_tpl1_input(score_hi, age_cut - 1, amt_base, non_t1, non_r, false),
                // 5. Rule 3 hit via r1, age at age_cut (would fall through to ELSE if Rule 3 omitted)
                make_tpl1_input(score_lo, age_cut, amt_base, non_t1, r1, false),
                // 6. Rule 3 hit via r2, age at age_cut
                make_tpl1_input(score_lo, age_cut, amt_base, non_t1, r2, false),
                // 7. age_cut - 1 boundary (ELSE)
                make_tpl1_input(score_lo, age_cut - 1, amt_base, non_t1, r1, false),
                // 8. wrong region for Rule 3 (ELSE)
                make_tpl1_input(score_lo, age_cut, amt_base, non_t1, non_r, false),
                // 9. ELSE clamp low bound (lo >= 10)
                make_tpl1_input(score_lo, age_cut - 1, 5, non_t1, non_r, false),
                // 10. ELSE clamp high bound (hi < 400)
                make_tpl1_input(score_lo, age_cut - 1, 500, non_t1, non_r, false),
            ];
            (prog, spec, inputs)
        } else {
            let mut remaining: Vec<&str> = labels.to_vec();
            let l1 = remaining.remove(rng.range(0, remaining.len() as i64) as usize);
            let l2 = remaining.remove(rng.range(0, remaining.len() as i64) as usize);
            let l3 = remaining.remove(rng.range(0, remaining.len() as i64) as usize);
            let lf = remaining.remove(rng.range(0, remaining.len() as i64) as usize);
            let flag_str = if flag_val { "true" } else { "false" };
            let prog = format!(
                "WHEN flagged == {flag_str} AND score < {score_lo} => TAG {l1}; \
                 WHEN tier == {t1} AND score >= {score_hi} => TAG {l2}; \
                 WHEN region IN [{r1},{r2}] => TAG {l3}; \
                 ELSE => TAG {lf}"
            );
            let spec = vec![
                format!(
                    "Rule 1: if flagged is {flag_str} and score < {score_lo}, output tag '{l1}'."
                ),
                format!("Rule 2: else if tier is {t1} and score >= {score_hi}, output tag '{l2}'."),
                format!("Rule 3: else if region is {r1} or {r2}, output tag '{l3}'."),
                format!("Rule 4 (fallback): otherwise output tag '{lf}'."),
            ];
            let inputs = vec![
                // 1. Rule 1 hit
                make_tpl1_input(score_lo - 1, 30, 100, non_t1, non_r, flag_val),
                // 2. score_lo boundary (ELSE)
                make_tpl1_input(score_lo, 30, 100, non_t1, non_r, flag_val),
                // 3. wrong flag for Rule 1 (ELSE)
                make_tpl1_input(score_lo - 1, 30, 100, non_t1, non_r, !flag_val),
                // 4. Rule 2 hit
                make_tpl1_input(score_hi, 30, 100, t1, non_r, !flag_val),
                // 5. score_hi - 1 boundary (ELSE)
                make_tpl1_input(score_hi - 1, 30, 100, t1, non_r, !flag_val),
                // 6. wrong tier for Rule 2 (ELSE)
                make_tpl1_input(score_hi, 30, 100, non_t1, non_r, !flag_val),
                // 7. Rule 3 hit via r1
                make_tpl1_input(score_lo, 30, 100, non_t1, r1, !flag_val),
                // 8. Rule 3 hit via r2
                make_tpl1_input(score_lo, 30, 100, non_t1, r2, !flag_val),
                // 9. ELSE fallback
                make_tpl1_input(score_lo, 30, 100, non_t1, non_r, !flag_val),
            ];
            (prog, spec, inputs)
        };

        let mut test_cases = Vec::with_capacity(raw_inputs.len());
        for input in raw_inputs {
            let expected =
                eval_tpl1_program(&reference_program, &input).expect("generated program is valid");
            test_cases.push(TplTestCase { input, expected });
        }

        let prompt = format!(
            "Write a single-line TPL-1 policy program implementing these rules in order:\n{}\n\
             Syntax: WHEN <pred> [AND <pred>]* => <action>; ...; ELSE => <action>\n\
             Fields: score (int), age (int), amount (int), tier (str), region (str), flagged (bool).\n\
             Ops: ==, !=, >=, <=, >, <, IN [a,b]. Actions: SET v | ADD n | MUL n | CLAMP lo hi | TAG label.",
            spec_rules.join("\n")
        );

        examples.push(TplExample {
            id: format!("tpl1v2-{seed}-{idx:04}"),
            task: "tpl1_novel_dsl_v2".to_string(),
            prompt,
            spec_rules,
            test_cases,
            reference_program,
        });
    }

    let manifest_bytes = serde_json::to_vec(&examples).expect("serialize examples");
    let mut hasher = Sha256::new();
    hasher.update(&manifest_bytes);
    let manifest_sha256 = hex::encode(hasher.finalize());

    (examples, manifest_sha256)
}

/// Generate a complete sealed `tpl1-v2` dataset with branch-and-boundary test coverage.
pub fn generate_tpl1_v2_dataset(seed: u64, count: usize) -> TplDataset {
    let (examples, manifest_sha256) = generate_tpl1_v2_examples(seed, count);
    TplDataset {
        schema: "tpl1-dataset-v2".to_string(),
        language: "TPL-1".to_string(),
        seed,
        count,
        manifest_sha256,
        examples,
    }
}
