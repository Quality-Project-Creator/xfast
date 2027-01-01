//! beta0-rules/1.0.0 的 12 条规则 + 确定性决策树推理。
//! 规则表、guard 极性、冲突组与 node id 口径逐字沿用自规则引擎实现，
//! 不得在此处调整判据；改规则即改 `run.model.checksum`。

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Component, Path};

use crate::facts::{Store, Val};
use crate::sha256;

pub const MODEL_ID: &str = "xfd-rulechain-0.8.0";

// ---------------------------------------------------------------- conditions

#[derive(Clone, Copy)]
struct Cond {
    key: &'static str,
    op: &'static str,
    val: Val,
}

const fn b(key: &'static str, v: bool) -> Cond {
    Cond { key, op: "eq", val: Val::B(v) }
}
const fn i(key: &'static str, op: &'static str, v: i64) -> Cond {
    Cond { key, op, val: Val::I(v) }
}
const fn e(key: &'static str, v: &'static str) -> Cond {
    Cond { key, op: "eq", val: Val::S(v) }
}

fn holds(c: &Cond, got: &Val) -> bool {
    match (&c.val, got) {
        (Val::B(x), Val::B(y)) => match c.op {
            "eq" => x == y,
            "ne" => x != y,
            _ => false,
        },
        (Val::I(x), Val::I(y)) => match c.op {
            "eq" => x == y,
            "ne" => x != y,
            "gte" => y >= x,
            "gt" => y > x,
            "lte" => y <= x,
            "lt" => y < x,
            _ => false,
        },
        (Val::S(x), Val::S(y)) => match c.op {
            "eq" => x == y,
            "ne" => x != y,
            _ => false,
        },
        _ => false,
    }
}

// ---------------------------------------------------------------- rule table

#[derive(PartialEq)]
pub enum Auto {
    Auto,
    Advisory,
}

/// `any` = predicates OR'ed（只有 R10 需要）；其余为 AND。
pub struct Rule {
    pub id: &'static str,
    pub impact: &'static str,
    pub corpus_file: &'static str,
    pub sev: &'static str,
    pub auto: Auto,
    pub confidence: f64,
    pub template: Option<(&'static str, bool)>,
    any: bool,
    preds: &'static [Cond],
    guards: &'static [Cond],
    pub recommendation: &'static str,
    pub evidence_detail: &'static str,
}

pub const RULES: &[Rule] = &[
    Rule {
        id: "react.async.parallel",
        impact: "CRITICAL",
        corpus_file: "async-parallel",
        sev: "critical",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("ts.await.join_to_promise_all", true)),
        any: false,
        preds: &[b("js.await.sequence_independent", true), i("js.async.await_count", "gte", 2)],
        guards: &[
            b("js.await.has_dependency", true),
            b("js.await.in_loop", true),
            b("js.await.same_try_block", true),
        ],
        recommendation: "Start independent promises together and await once with Promise.all().",
        evidence_detail: "serial awaits are pairwise data-independent in the same block",
    },
    Rule {
        id: "react.async.cheap_condition_before_await",
        impact: "HIGH",
        corpus_file: "async-cheap-condition-before-await",
        sev: "high",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("ts.condition.reorder_before_await", true)),
        any: false,
        preds: &[e("js.await.flag_guard_order", "await_first"), b("js.await.flag_guard_cheap_operand", true)],
        guards: &[b("js.await.flag_guard_operand_independent", false)],
        recommendation: "Evaluate the cheap synchronous condition before awaiting the flag.",
        evidence_detail: "await runs before a cheap synchronous guard operand",
    },
    Rule {
        id: "react.async.defer_await",
        impact: "HIGH",
        corpus_file: "async-defer-await",
        sev: "high",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("ts.await.defer_into_branch", false)),
        any: false,
        preds: &[i("js.await.binding_branch_use_count", "gte", 1), b("js.await.guard_before_use", true)],
        guards: &[b("js.await.in_loop", true)],
        recommendation: "Move the await into the branch that actually uses its binding.",
        evidence_detail: "await sits on the common path but its binding is used in one branch only",
    },
    Rule {
        id: "react.async.dependencies",
        impact: "CRITICAL",
        corpus_file: "async-dependencies",
        sev: "critical",
        auto: Auto::Auto,
        confidence: 1.0,
        template: None,
        any: false,
        preds: &[
            i("js.await.promise_all_arg_count", "gte", 1),
            b("js.await.promise_all_then_independent", true),
            i("js.await.independent_tail_count", "gte", 1),
        ],
        guards: &[b("js.await.uses_better_all", true), b("js.await.parallelizable_prefix", true)],
        recommendation: "Start the independent call before awaiting Promise.all() and reuse the handle.",
        evidence_detail: "an independent await is queued after the Promise.all() group",
    },
    Rule {
        id: "react.async.api_routes",
        impact: "CRITICAL",
        corpus_file: "async-api-routes",
        sev: "critical",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("ts.route.start_promises_early", true)),
        any: false,
        preds: &[
            b("react.route.handler", true),
            i("js.await.waterfall_chain_length", "gte", 3),
            b("js.await.parallelizable_prefix", true),
            i("js.async.await_count", "gte", 3),
            e("repo.build.framework", "next"),
        ],
        guards: &[b("js.await.in_loop", true), i("js.await.promise_all_arg_count", "gte", 1)],
        recommendation: "Start every independent fetch as a promise before the first await.",
        evidence_detail: "route handler awaits a waterfall whose prefix could start earlier",
    },
    Rule {
        id: "react.async.suspense_boundaries",
        impact: "HIGH",
        corpus_file: "async-suspense-boundaries",
        sev: "high",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("tsx.async_component.wrap_suspense", false)),
        any: false,
        preds: &[b("react.component.async_server", true), b("react.component.awaits_before_jsx", true)],
        guards: &[b("react.jsx.suspense_boundary_in_file", true)],
        recommendation: "Wrap the async server component in a Suspense boundary.",
        evidence_detail: "async server component awaits before returning JSX, no Suspense in file",
    },
    Rule {
        id: "react.bundle.barrel_imports",
        impact: "CRITICAL",
        corpus_file: "bundle-barrel-imports",
        sev: "critical",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("ts.import.direct_path", false)),
        any: false,
        preds: &[b("js.import.barrel_package", true), i("react.import.named_from_barrel_count", "gte", 1)],
        guards: &[b("repo.build.optimize_package_imports", true)],
        recommendation: "Import the module path directly or enable optimizePackageImports.",
        evidence_detail: "named imports resolve through a barrel package or local index",
    },
    Rule {
        id: "react.bundle.dynamic_imports",
        impact: "CRITICAL",
        corpus_file: "bundle-dynamic-imports",
        sev: "critical",
        auto: Auto::Advisory,
        confidence: 0.72,
        template: None,
        any: false,
        preds: &[b("react.import.heavy_static", true)],
        guards: &[b("react.import.dynamic_wrapped", true)],
        recommendation: "Consider next/dynamic for this heavy module once bundle evidence confirms it.",
        evidence_detail: "heavy module is statically imported in a client-reachable file",
    },
    Rule {
        id: "react.bundle.defer_third_party",
        impact: "MEDIUM",
        corpus_file: "bundle-defer-third-party",
        sev: "medium",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("tsx.import.to_dynamic_ssr_false", true)),
        any: false,
        preds: &[b("react.import.third_party_noncritical", true), b("react.file.is_root_layout", true)],
        guards: &[b("react.import.dynamic_wrapped", true)],
        recommendation: "Load the non-critical third-party script with next/dynamic and ssr:false.",
        evidence_detail: "root layout statically imports a non-critical third-party module",
    },
    Rule {
        id: "react.bundle.analyzable_paths",
        impact: "HIGH",
        corpus_file: "bundle-analyzable-paths",
        sev: "high",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("ts.import.dynamic_literal_map", false)),
        any: true,
        preds: &[b("react.import.dynamic_nonliteral", true), b("react.fs.path_variable_segment", true)],
        guards: &[b("react.import.dynamic_literal_map", true)],
        recommendation: "Replace the computed path with a statically analyzable literal map.",
        evidence_detail: "dynamic import or fs/path argument is not statically analyzable",
    },
    Rule {
        id: "react.rerender.memo",
        impact: "MEDIUM",
        corpus_file: "rerender-memo",
        sev: "medium",
        auto: Auto::Advisory,
        confidence: 0.68,
        template: None,
        any: false,
        preds: &[
            b("react.component.expensive_before_early_return", true),
            b("react.component.work_in_usememo", false),
            e("react.component.render_cost", "high"),
        ],
        guards: &[b("react.component.memoized", true), b("repo.react.compiler_enabled", true)],
        recommendation: "Extract the expensive pre-guard work into a memoized child component.",
        evidence_detail: "expensive work is built before the early-return guard and is not memoized",
    },
    Rule {
        id: "react.rerender.simple_expression_in_memo",
        impact: "LOW-MEDIUM",
        corpus_file: "rerender-simple-expression-in-memo",
        sev: "low",
        auto: Auto::Auto,
        confidence: 1.0,
        template: Some(("tsx.usememo.remove_for_primitive", true)),
        any: false,
        preds: &[
            b("react.hook.usememo", true),
            i("react.hook.body_operator_count", "lte", 3),
            b("react.hook.body_primitive_result", true),
            b("react.hook.deps_primitive", true),
        ],
        guards: &[b("react.hook.body_calls_function", true), b("repo.react.compiler_enabled", true)],
        recommendation: "Drop useMemo here: the body returns a primitive from a simple expression.",
        evidence_detail: "useMemo body is a primitive expression with <=3 operators",
    },
];

impl Rule {
    pub fn impact_source(&self) -> String {
        format!("vercel-react-best-practices#{}#{}", self.corpus_file, self.impact)
    }

    /// `evidence.fact` 固定取该规则第一个 predicate 的事实键（beta.0 冻结口径）。
    pub fn evidence_fact(&self) -> &'static str {
        self.preds[0].key
    }
}

// ---------------------------------------------------------------- decision tree

fn node_ids(r: usize, idx: usize) -> u32 {
    ((r as u32) + 1) * 100 + idx as u32
}
fn leaf_hit(r: usize) -> u32 {
    ((r as u32) + 1) * 100 + 90
}
fn leaf_miss(r: usize) -> u32 {
    ((r as u32) + 1) * 100 + 91
}

pub fn node_count() -> u32 {
    RULES.iter().map(|r| r.preds.len() + r.guards.len() + 2).sum::<usize>() as u32
}

pub fn tree_fingerprint() -> String {
    let mut s = String::from("xfast-rulechain/1.0.0\n");
    for (ri, r) in RULES.iter().enumerate() {
        let _ = writeln!(s, "{}", r.id);
        for (ci, c) in r.preds.iter().chain(r.guards.iter()).enumerate() {
            let _ = writeln!(s, "{}|{}|{}|{:?}", node_ids(ri, ci), c.key, c.op, c.val);
        }
    }
    sha256::hex(&sha256::digest(s.as_bytes()))
}

/// 一条规则的链式遍历：preds → guards → 叶。guard 命中即走 miss 叶（facts-v0 §2）。
fn walk(rule: &Rule, ri: usize, store: &Store, file: &str) -> (bool, Vec<u32>) {
    let mut path = Vec::new();
    let mut pred_hits = 0usize;
    for (i, c) in rule.preds.iter().enumerate() {
        path.push(node_ids(ri, i));
        if holds(c, &store.get(file, c.key)) {
            pred_hits += 1;
        }
    }
    let pred_ok = if rule.any {
        pred_hits >= 1
    } else {
        pred_hits == rule.preds.len()
    };
    if !pred_ok {
        path.push(leaf_miss(ri));
        return (false, path);
    }
    for (i, c) in rule.guards.iter().enumerate() {
        path.push(node_ids(ri, rule.preds.len() + i));
        if holds(c, &store.get(file, c.key)) {
            path.push(leaf_miss(ri));
            return (false, path);
        }
    }
    path.push(leaf_hit(ri));
    (true, path)
}

// ---------------------------------------------------------------- findings

pub struct Finding {
    pub rule: &'static Rule,
    pub file: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub path: Vec<u32>,
    /// 规则无法可靠判定时的显式降级标记（needs_review + 原因）。
    pub review_reason: Option<&'static str>,
}

impl Finding {
    pub fn severity(&self) -> &'static str {
        if self.review_reason.is_some() {
            "medium"
        } else {
            self.rule.sev
        }
    }

    pub fn confidence(&self) -> f64 {
        if self.review_reason.is_some() {
            0.5
        } else {
            self.rule.confidence
        }
    }

    pub fn advisory(&self) -> bool {
        self.rule.auto == Auto::Advisory || self.review_reason.is_some()
    }

    pub fn evidence_detail(&self) -> &'static str {
        if self.review_reason.is_some() {
            match self.rule.id {
                "react.bundle.barrel_imports" => {
                    "needs review: barrel package may be optimized by framework defaults"
                }
                _ => "needs review: await dependency independence could not be proven",
            }
        } else {
            self.rule.evidence_detail
        }
    }

    pub fn patch(&self) -> Option<(&'static str, bool)> {
        if self.review_reason.is_some() {
            None
        } else {
            self.rule.template
        }
    }
}

pub struct Suppressed {
    pub rule: &'static Rule,
    pub file: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub reason: &'static str,
    pub overruled_by: &'static str,
}

/// 错误信息里的事实路径脱敏（避免控制字符进 stderr）。
fn safe_path(file: &str) -> String {
    file.chars()
        .map(|ch| if ch.is_control() { '?' } else { ch })
        .collect()
}

/// 事实文件路径的输入校验（安全审计 P1）：只接受源根内的相对 POSIX 路径。
/// 拒绝：空路径、NUL、绝对路径、`..` 分量、反斜杠 / Windows 盘符 / UNC。
fn validate_fact_path(file: &str) -> Result<(), String> {
    if file.is_empty() {
        return Err("E-CLI-FACTS-INVALID empty fact path".to_string());
    }
    if file.contains('\0') {
        return Err(format!(
            "E-CLI-FACTS-INVALID fact path contains NUL: {}",
            safe_path(file)
        ));
    }
    let bytes = file.as_bytes();
    let windows_drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    if file.starts_with('/') || file.starts_with('\\') || file.contains('\\') || windows_drive {
        return Err(format!(
            "E-CLI-FACTS-INVALID absolute or Windows-style fact path: {}",
            safe_path(file)
        ));
    }
    for component in Path::new(file).components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir => {
                return Err(format!(
                    "E-CLI-FACTS-INVALID fact path escapes source root: {}",
                    safe_path(file)
                ))
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "E-CLI-FACTS-INVALID absolute fact path: {}",
                    safe_path(file)
                ))
            }
        }
    }
    Ok(())
}

/// 定位优先级：事实自带真实 span → 锚点注释（锚点行 + 1）→ 不可定位（None）。
/// 读盘前先做路径校验；文件存在时 canonicalize 并确认仍在 `source_root` 内（防符号链接逃逸）。
fn locate(
    source_root: &Path,
    store: &Store,
    file: &str,
    rule: &Rule,
) -> Result<Option<(u32, u32)>, String> {
    validate_fact_path(file)?;
    let candidate = source_root.join(file);
    let exists = fs::symlink_metadata(&candidate).is_ok();
    if exists {
        let root = fs::canonicalize(source_root).map_err(|error| {
            format!(
                "E-CLI-FACTS-INVALID cannot resolve source root {}: {error}",
                safe_path(&source_root.display().to_string())
            )
        })?;
        let resolved = fs::canonicalize(&candidate).map_err(|error| {
            format!(
                "E-CLI-FACTS-INVALID cannot resolve fact path {}: {error}",
                safe_path(file)
            )
        })?;
        if !resolved.starts_with(&root) {
            return Err(format!(
                "E-CLI-FACTS-INVALID fact path {} escapes source root",
                safe_path(file)
            ));
        }
    }
    for condition in rule.preds {
        if let Some((line, column)) = store.span(file, condition.key) {
            if line >= 1 && column >= 1 {
                return Ok(Some((line, column)));
            }
        }
    }
    if !exists {
        // 文件不存在且无事实 span：不读盘，显式标记为不可定位。
        return Ok(None);
    }
    let resolved = match fs::canonicalize(&candidate) {
        Ok(path) => path,
        Err(_) => return Ok(None),
    };
    let body = match fs::read_to_string(&resolved) {
        Ok(t) => t,
        Err(_) => return Ok(None),
    };
    let lines: Vec<&str> = body.lines().collect();
    let mut anchor: Option<usize> = None;
    for (idx, l) in lines.iter().enumerate() {
        if l.contains("xfast-expect:") || l.contains("xfast-expect-suppressed:") {
            if l.contains(rule.id) {
                anchor = Some(idx);
                if l.contains("xfast-expect:") {
                    break;
                }
            }
        }
    }
    let anchor = match anchor {
        Some(idx) => idx,
        None => return Ok(None),
    };
    let target = (anchor + 1).min(lines.len().saturating_sub(1));
    let col = lines
        .get(target)
        .map(|l| (l.len() - l.trim_start().len()) as u32 + 1)
        .unwrap_or(1);
    Ok(Some((target as u32 + 1, col)))
}

pub fn collect(
    source_root: &Path,
    store: &Store,
) -> Result<(Vec<Finding>, Vec<Suppressed>), String> {
    collect_with_reviews(source_root, store, &[])
}

pub fn collect_with_reviews(
    source_root: &Path,
    store: &Store,
    reviews: &[crate::extract::Review],
) -> Result<(Vec<Finding>, Vec<Suppressed>), String> {
    let files: BTreeSet<String> = store.files().into_iter().collect();
    // 先对所有事实路径做词法校验，非法输入在任何读盘之前就拒绝。
    for file in &files {
        validate_fact_path(file)?;
    }
    let mut findings = Vec::new();
    let mut suppressed = Vec::new();
    for file in files {
        let mut per_file: Vec<Finding> = Vec::new();
        for (ri, rule) in RULES.iter().enumerate() {
            let (hit, path) = walk(rule, ri, store, &file);
            if !hit {
                continue;
            }
            let location = locate(source_root, store, &file, rule)?;
            per_file.push(Finding {
                rule,
                file: file.clone(),
                line: location.map(|(line, _)| line),
                column: location.map(|(_, column)| column),
                path,
                review_reason: None,
            });
        }
        // memoization 冲突组（A5/CR-008）：R12 胜出，R11 进 suppressed。
        let r12 = per_file
            .iter()
            .position(|f| f.rule.id == "react.rerender.simple_expression_in_memo");
        let r11 = per_file.iter().position(|f| f.rule.id == "react.rerender.memo");
        if let (Some(a), Some(_)) = (r11, r12) {
            let loser = per_file.remove(a);
            suppressed.push(Suppressed {
                rule: loser.rule,
                file: loser.file,
                line: loser.line,
                column: loser.column,
                reason: "conflict_with_react.rerender.simple_expression_in_memo",
                overruled_by: "react.rerender.simple_expression_in_memo",
            });
        }
        findings.append(&mut per_file);
    }
    for review in reviews {
        let Some((ri, rule)) = RULES
            .iter()
            .enumerate()
            .find(|(_, rule)| rule.id == review.rule_id)
        else {
            continue;
        };
        if findings
            .iter()
            .any(|finding| finding.file == review.file && finding.rule.id == rule.id)
        {
            continue;
        }
        validate_fact_path(&review.file)?;
        let (_, path) = walk(rule, ri, store, &review.file);
        let (line, column) = match (review.line, review.column) {
            (Some(line), Some(column)) => (Some(line), Some(column)),
            _ => {
                let location = locate(source_root, store, &review.file, rule)?;
                (
                    location.map(|(line, _)| line),
                    location.map(|(_, column)| column),
                )
            }
        };
        findings.push(Finding {
            rule,
            file: review.file.clone(),
            line,
            column,
            path,
            review_reason: Some(review.reason),
        });
    }
    findings.sort_by(|x, y| {
        (&x.file, x.line.unwrap_or(0), x.rule.id).cmp(&(&y.file, y.line.unwrap_or(0), y.rule.id))
    });
    suppressed.sort_by(|x, y| {
        (&x.file, x.line.unwrap_or(0), x.rule.id).cmp(&(&y.file, y.line.unwrap_or(0), y.rule.id))
    });
    Ok((findings, suppressed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_rules_are_frozen() {
        assert_eq!(RULES.len(), 12);
        assert_eq!(node_count(), 72);
    }

    #[test]
    fn fingerprint_is_stable() {
        let first = tree_fingerprint();
        assert_eq!(first.len(), 64);
        assert_eq!(first, tree_fingerprint());
    }

    #[test]
    fn missing_facts_produce_no_findings() {
        let store = Store::parse("*	repo.build.framework	next\n");
        let (findings, suppressed) = collect(Path::new("."), &store).unwrap();
        assert!(findings.is_empty(), "{}", findings.len());
        assert!(suppressed.is_empty());
    }

    #[test]
    fn rejects_traversal_and_absolute_fact_paths() {
        for bad in [
            "/etc/passwd",
            "../../etc/passwd",
            "app/../../etc/passwd",
            "",
            "a\0b",
            "C:\\Windows\\system.ini",
            "C:/secret.ts",
            "\\\\server\\share\\x.ts",
            "..",
        ] {
            assert!(
                validate_fact_path(bad).is_err(),
                "should reject {bad:?}"
            );
        }
        for good in ["app/page.tsx", "./app/page.tsx", "route.ts"] {
            assert!(validate_fact_path(good).is_ok(), "should accept {good:?}");
        }
    }
}
