//! 端到端：`analyze` 读取事实向量 → 12 条规则 → C-1 报告。
//! 判据来源：tests/fixtures/spec F1–F6 §4（A 判据）+ yaml-v1 §4.5（键序/排序）。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");

const CASES: [&str; 6] = [
    "react-mini",
    "react-async-waterfall",
    "react-bundle",
    "react-rerender",
    "react-guards",
    "react-clean",
];

/// F1–F6 的期望 findings 规则序列（与 fixture §3 逐条一致，含排序键 file,line,rule）。
const EXPECTED_RULES: [&[&str]; 6] = [
    &[
        "react.async.parallel",
        "react.async.cheap_condition_before_await",
        "react.async.defer_await",
    ],
    &[
        "react.async.dependencies",
        "react.async.api_routes",
        "react.async.suspense_boundaries",
    ],
    &[
        "react.bundle.analyzable_paths",
        "react.bundle.barrel_imports",
        "react.bundle.dynamic_imports",
        "react.bundle.defer_third_party",
        "react.bundle.analyzable_paths",
    ],
    &[
        "react.rerender.simple_expression_in_memo",
        "react.rerender.simple_expression_in_memo",
        "react.rerender.memo",
    ],
    &[],
    &[],
];

/// 期望 suppressed：只有 F4 有 1 条（A5/CR-008 冲突组）。
const EXPECTED_SUPPRESSED: [&[&str]; 6] = [
    &[],
    &[],
    &[],
    &["react.rerender.memo"],
    &[],
    &[],
];

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("xfast-facts-{}-{}", std::process::id(), id));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_in(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xfast"))
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("failed to spawn xfast")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is not UTF-8")
}

fn fixture(case: &str) -> String {
    format!("{FIXTURES}/{case}")
}

fn analyze_case(case: &str) -> String {
    let dir = TempDir::new();
    let output = run_in(dir.path(), &["analyze", &fixture(case)]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{case} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout(&output)
}

fn finding_rules(yaml: &str) -> Vec<String> {
    yaml.lines()
        .filter_map(|line| line.strip_prefix("    rule: "))
        .map(str::to_string)
        .collect()
}

fn suppressed_rules(yaml: &str) -> Vec<String> {
    yaml.lines()
        .filter_map(|line| line.strip_prefix("  - rule: "))
        .map(str::to_string)
        .collect()
}

fn top_level_order(yaml: &str) -> Vec<String> {
    yaml.lines()
        .filter(|line| !line.starts_with(' ') && line.contains(':'))
        .map(|line| line.split(':').next().unwrap().to_string())
        .collect()
}

#[test]
fn fixtures_reproduce_frozen_goldens_byte_for_byte() {
    for case in CASES {
        let expected = fs::read_to_string(format!("{FIXTURES}/{case}/expected.yaml")).unwrap();
        assert_eq!(analyze_case(case), expected, "{case} drifted from golden");
    }
}

#[test]
fn finding_and_suppressed_matrix_matches_f1_to_f6() {
    for (index, case) in CASES.iter().enumerate() {
        let yaml = analyze_case(case);
        assert_eq!(finding_rules(&yaml), EXPECTED_RULES[index], "{case} findings");
        assert_eq!(
            suppressed_rules(&yaml),
            EXPECTED_SUPPRESSED[index],
            "{case} suppressed"
        );
        let count_line = format!("  findings: {}\n", EXPECTED_RULES[index].len());
        assert!(yaml.contains(&count_line), "{case} summary count");
    }
}

#[test]
fn all_twelve_rules_are_reachable_from_fixtures() {
    let mut seen: Vec<String> = Vec::new();
    for case in CASES {
        for rule in finding_rules(&analyze_case(case)) {
            if !seen.contains(&rule) {
                seen.push(rule);
            }
        }
    }
    seen.sort();
    let mut expected: Vec<String> = vec![
        "react.async.api_routes",
        "react.async.cheap_condition_before_await",
        "react.async.defer_await",
        "react.async.dependencies",
        "react.async.parallel",
        "react.async.suspense_boundaries",
        "react.bundle.analyzable_paths",
        "react.bundle.barrel_imports",
        "react.bundle.defer_third_party",
        "react.bundle.dynamic_imports",
        "react.rerender.memo",
        "react.rerender.simple_expression_in_memo",
    ]
    .iter()
    .map(|rule| rule.to_string())
    .collect();
    expected.sort();
    assert_eq!(seen, expected, "12 条规则必须全部由 F1–F6 覆盖");
}

#[test]
fn facts_mode_emits_environment_and_contract_key_order() {
    let yaml = analyze_case("react-mini");
    assert_eq!(
        top_level_order(&yaml),
        vec![
            "schema_version",
            "tool",
            "run",
            "environment",
            "capabilities",
            "findings",
            "budgets",
            "metrics",
            "verdict",
            "summary",
            "suppressed",
        ]
    );
    assert!(yaml.contains("  stacks: [react]\n"));
    assert!(yaml.contains("  target: input\n"));
    assert!(yaml.contains("  analysis: full\n  measurement: degraded\n"));
    assert!(yaml.contains("    id: xfd-rulechain-0.8.0\n"));
}

#[test]
fn facts_mode_is_byte_deterministic_across_runs_and_formats() {
    let dir = TempDir::new();
    let target = fixture("react-bundle");
    let first = run_in(dir.path(), &["analyze", &target, "--format", "json"]);
    let second = run_in(
        dir.path(),
        &["analyze", &target, "--format", "json", "--max-threads", "4"],
    );
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(first.stdout, second.stdout);

    let json = stdout(&first);
    assert!(json.starts_with("{\"schema_version\":1,"));
    assert!(json.contains("\"environment\":{}"));
    assert!(json.contains("\"analysis\":\"full\""));
    assert!(json.contains("\"findings\":[{\"id\":\"F-001\""));
    assert!(json.ends_with("]}\n"));

    let yaml_first = analyze_case("react-bundle");
    let yaml_second = analyze_case("react-bundle");
    assert_eq!(yaml_first, yaml_second);
}

#[test]
fn explicit_facts_flag_matches_autodetection() {
    let dir = TempDir::new();
    let target = fixture("react-rerender");
    let facts = format!("{FIXTURES}/react-rerender/facts.tsv");
    let explicit = run_in(dir.path(), &["analyze", &target, "--facts", &facts]);
    assert_eq!(explicit.status.code(), Some(0));
    assert_eq!(stdout(&explicit), analyze_case("react-rerender"));
}

#[test]
fn facts_flag_works_on_a_plain_directory() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("app")).unwrap();
    fs::write(
        dir.path().join("app/page.tsx"),
        b"// xfast-expect: react.async.parallel\nexport default async function Page() {}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("facts.tsv"),
        b"*	repo.build.framework	next\napp/page.tsx	js.async.await_count	3\napp/page.tsx	js.await.sequence_independent	true\napp/page.tsx	js.await.has_dependency	false\n",
    )
    .unwrap();

    let output = run_in(dir.path(), &["analyze", "."]);
    assert_eq!(output.status.code(), Some(0));
    let yaml = stdout(&output);
    assert_eq!(finding_rules(&yaml), vec!["react.async.parallel"]);
    assert!(yaml.contains("  target: .\n"));
    assert!(yaml.contains("      file: app/page.tsx\n"));
    assert!(yaml.contains("      line: 2\n"));
    assert!(!yaml.contains(dir.path().to_str().unwrap()));
}

#[test]
fn fail_on_threshold_sets_exit_code() {
    let dir = TempDir::new();
    let mini = fixture("react-mini");
    let guarded = fixture("react-guards");

    let high = run_in(dir.path(), &["analyze", &mini, "--fail-on", "high"]);
    assert_eq!(high.status.code(), Some(1));
    assert!(!stdout(&high).is_empty());

    let critical = run_in(dir.path(), &["analyze", &mini, "--fail-on", "critical"]);
    assert_eq!(critical.status.code(), Some(1));

    let none = run_in(dir.path(), &["analyze", &mini, "--fail-on", "none"]);
    assert_eq!(none.status.code(), Some(0));

    let clean = run_in(dir.path(), &["analyze", &guarded, "--fail-on", "low"]);
    assert_eq!(clean.status.code(), Some(0));
}

#[test]
fn skeleton_mode_without_facts_is_unavailable_exit_five() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("app")).unwrap();
    fs::write(dir.path().join("app/page.tsx"), b"export default function P(){}\n").unwrap();
    let output = run_in(dir.path(), &["analyze", "."]);
    // 普通目录（无 facts.tsv / --facts / --extract）= 不可分析 → 退出码 5。
    assert_eq!(output.status.code(), Some(5));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-CLI-UNAVAILABLE"));
    let yaml = stdout(&output);
    assert!(yaml.contains("findings: []\n"));
    assert!(yaml.contains("  stacks: []\n"));
    assert!(yaml.contains("  analysis: partial\n  measurement: unavailable\n"));
    assert!(yaml.contains("    id: xfd-skeleton-0.8.0\n"));
    assert!(!yaml.contains("environment:"));
}

#[test]
fn empty_directory_is_unavailable_exit_five() {
    let dir = TempDir::new();
    let output = run_in(dir.path(), &["analyze", "."]);
    assert_eq!(output.status.code(), Some(5));
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(stderr.contains("E-CLI-UNAVAILABLE"), "{stderr}");
    let yaml = stdout(&output);
    assert!(yaml.contains("findings: []\n"));
    assert!(yaml.ends_with("suppressed: []\n"));
}

#[test]
fn clean_fixture_with_facts_still_exits_zero() {
    // F6 react-clean（有事实输入、0 findings）必须仍是 0，与「不可分析」的 5 区分。
    let dir = TempDir::new();
    for case in ["react-clean", "react-guards"] {
        let output = run_in(dir.path(), &["analyze", &fixture(case)]);
        assert_eq!(output.status.code(), Some(0), "{case}");
        let yaml = stdout(&output);
        assert!(yaml.contains("findings: []\n"), "{case}");
        assert!(yaml.contains("  analysis: full\n"), "{case}");
        assert!(yaml.contains("  stacks: [react]\n"), "{case}");
    }
}

#[test]
fn extract_without_sources_exits_five() {
    let dir = TempDir::new();
    fs::write(dir.path().join("notes.txt"), b"not source\n").unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--extract"]);
    assert_eq!(output.status.code(), Some(5));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-CLI-UNAVAILABLE"));
}

#[test]
fn advisory_is_omitted_when_false_in_yaml_and_json() {
    let dir = TempDir::new();

    // F3 react-bundle：只有 R8（react.bundle.dynamic_imports）是 advisory。
    let yaml = analyze_case("react-bundle");
    assert_eq!(yaml.matches("    advisory: true\n").count(), 1);
    assert!(!yaml.contains("advisory: false"));

    let json = stdout(&run_in(
        dir.path(),
        &["analyze", &fixture("react-bundle"), "--format", "json"],
    ));
    assert_eq!(json.matches("\"advisory\":true").count(), 1);
    assert!(!json.contains("\"advisory\":false"), "{json}");

    // F4 react-rerender：只有 R11（react.rerender.memo）是 advisory。
    let json = stdout(&run_in(
        dir.path(),
        &["analyze", &fixture("react-rerender"), "--format", "json"],
    ));
    assert_eq!(json.matches("\"advisory\":true").count(), 1);
    assert!(!json.contains("\"advisory\":false"));

    // F1 react-mini：无 advisory finding，两种格式都不应出现该键。
    let yaml = analyze_case("react-mini");
    assert!(!yaml.contains("advisory"));
    let json = stdout(&run_in(
        dir.path(),
        &["analyze", &fixture("react-mini"), "--format", "json"],
    ));
    assert!(!json.contains("advisory"), "{json}");
}

#[test]
fn missing_facts_file_exits_three_with_empty_stdout() {
    let dir = TempDir::new();
    fs::write(dir.path().join("a.ts"), b"x").unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--facts", "no-such-facts.tsv"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(stdout(&output).is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-CLI-FACTS"));
}

#[test]
fn extract_mode_is_heuristic_and_deviation_is_pinned() {
    // `--extract` 没有 AST，是 heuristic/partial。实测偏离只有两处，且都是
    // 事实向量的手工裁决与 facts-v0 字面定义的冲突（详见 REPORT.md §4）：
    //   F1 多出一条 react.async.suspense_boundaries（F24 字面为 async_server=true）
    //   F2 少一条 react.async.dependencies（F18 字面要求尾部 await 不引用绑定）
    let dir = TempDir::new();
    let mut deviations: Vec<(&str, Vec<String>)> = Vec::new();

    for case in CASES {
        let output = run_in(dir.path(), &["analyze", &fixture(case), "--extract"]);
        assert_eq!(output.status.code(), Some(0));
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("heuristic/partial"),
            "{case} 必须自报 heuristic/partial"
        );
        let yaml = stdout(&output);
        let rules = finding_rules(&yaml);
        let index = CASES.iter().position(|item| *item == case).unwrap();
        let expected: Vec<String> = EXPECTED_RULES[index]
            .iter()
            .map(|rule| rule.to_string())
            .collect();
        if rules != expected {
            let extra = rules.iter().filter(|rule| !expected.contains(rule)).count();
            let missing = expected.iter().filter(|rule| !rules.contains(rule)).count();
            assert_eq!(extra + missing, 1, "{case} 的偏离必须恰为一条");
            deviations.push((case, rules));
        }
        assert_eq!(
            suppressed_rules(&yaml),
            EXPECTED_SUPPRESSED[index],
            "{case} suppressed"
        );
    }

    let cases: Vec<&str> = deviations.iter().map(|entry| entry.0).collect();
    assert_eq!(cases, vec!["react-mini", "react-async-waterfall"]);
}

#[test]
fn findings_are_sorted_by_file_line_rule() {
    let yaml = analyze_case("react-bundle");
    let mut keys: Vec<(String, String, String)> = Vec::new();
    let mut file = String::new();
    let mut line = String::new();
    for text in yaml.lines() {
        if let Some(rest) = text.strip_prefix("      file: ") {
            file = rest.to_string();
        } else if let Some(rest) = text.strip_prefix("      line: ") {
            line = rest.to_string();
        } else if let Some(rest) = text.strip_prefix("    rule: ") {
            keys.push((file.clone(), line.clone(), rest.to_string()));
        }
    }
    assert!(!keys.is_empty());
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted, "findings 必须按 (file,line,rule) 升序");
}
