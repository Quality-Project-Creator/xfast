//! CLI 端到端测试：退出码、YAML v1 键序/纯度、确定性、契约闸、许可入口。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const TOP_LEVEL_ORDER: [&str; 10] = [
    "schema_version",
    "tool",
    "run",
    "capabilities",
    "findings",
    "budgets",
    "metrics",
    "verdict",
    "summary",
    "suppressed",
];

const MINIMAL_CONTRACT: &str = r#"{
  "schema_version": "1.0",
  "project": {"id": "demo", "root": ".", "language": "ts"},
  "commands": {
    "build": {"cmd": "npm run build"},
    "test": {"cmd": "npm test"}
  },
  "entrypoints": [{"path": "src/index.ts", "kind": "lib"}],
  "scope": {"forbidden_paths": ["spec/**", "licenses/**"]}
}"#;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("xfast-cli-{}-{}", std::process::id(), id));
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

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is not UTF-8")
}

fn top_level_order(yaml: &str) -> Vec<String> {
    yaml.lines()
        .filter(|line| !line.starts_with(' ') && line.contains(':'))
        .map(|line| line.split(':').next().unwrap().to_string())
        .collect()
}

fn run_id(yaml: &str) -> String {
    yaml.lines()
        .find(|line| line.trim_start().starts_with("id: "))
        .map(|line| line.trim_start()["id: ".len()..].to_string())
        .expect("run.id line missing")
}

fn assert_contract_report(yaml: &str) {
    assert_eq!(top_level_order(yaml), TOP_LEVEL_ORDER);
    assert!(yaml.starts_with("schema_version: 1\n"), "{yaml}");
    assert!(yaml.contains("  name: xfast\n"));
    assert!(yaml.contains("  version: 0.8.0-alpha.0\n"));
    assert!(yaml.contains("  corpus: performance-experts@1.0.3\n"));
    assert!(yaml.contains("  mode: analyze\n"));
    assert!(yaml.contains("  stacks: []\n"));
    assert!(yaml.contains("  offline: true\n"));
    assert!(yaml.contains("findings: []\n"));
    assert!(yaml.contains("budgets: []\n"));
    assert!(yaml.contains("metrics: {}\n"));
    assert!(yaml.contains("  ledger: .xfast/ledger.yaml\n"));
    assert!(yaml.contains("  findings: 0\n"));
    assert!(yaml.contains("  by_severity: {}\n"));
    assert!(yaml.contains("  estimated_total_gain: none\n"));
    assert!(yaml.ends_with("suppressed: []\n"));
    assert!(!yaml.contains("---"));
    assert!(yaml.is_ascii());

    let id = run_id(yaml);
    assert!(id.starts_with("sha256:"), "{id}");
    assert_eq!(id.len(), 71);
    assert!(id["sha256:".len()..]
        .chars()
        .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase()));
}

#[test]
fn version_forms_exit_zero() {
    let dir = TempDir::new();
    for args in [vec!["--version"], vec!["-V"], vec!["version"], vec![]] {
        let output = run_in(dir.path(), &args);
        assert_eq!(output.status.code(), Some(0), "args={args:?}");
        assert_eq!(
            stdout(&output),
            "xfast 0.8.0-alpha.0 (capacity: contract-preview)\n"
        );
        assert!(stderr(&output).is_empty());
    }
}

#[test]
fn help_exits_zero_and_lists_commands() {
    let dir = TempDir::new();
    for flag in ["--help", "-h", "help"] {
        let output = run_in(dir.path(), &[flag]);
        assert_eq!(output.status.code(), Some(0));
        let text = stdout(&output);
        assert!(text.contains("USAGE:"));
        assert!(text.contains("analyze <path>"));
        assert!(text.contains("licenses"));
        assert!(text.contains("version"));
    }
}

#[test]
fn usage_errors_exit_two_with_empty_stdout() {
    let dir = TempDir::new();
    let cases: [&[&str]; 8] = [
        &["frobnicate"],
        &["--bogus"],
        &["analyze"],
        &["analyze", "a", "b"],
        &["analyze", "--bogus", "."],
        &["analyze", ".", "--format", "xml"],
        &["analyze", ".", "--max-threads", "0"],
        &["licenses", "--format", "yaml"],
    ];
    for args in cases {
        let output = run_in(dir.path(), args);
        assert_eq!(output.status.code(), Some(2), "args={args:?}");
        assert!(stdout(&output).is_empty(), "args={args:?}");
        assert!(!stderr(&output).is_empty(), "args={args:?}");
    }
}

#[test]
fn analyze_missing_target_exits_three() {
    let dir = TempDir::new();
    let output = run_in(dir.path(), &["analyze", "does-not-exist"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("E-CLI-TARGET"));
}

#[test]
fn analyze_empty_directory_emits_yaml_v1() {
    let dir = TempDir::new();
    let output = run_in(dir.path(), &["analyze", "."]);
    // 无事实输入 = 不可分析（设计 §4.6 退出码 5）；报告仍按 C-1 输出。
    assert_eq!(output.status.code(), Some(5), "stderr={}", stderr(&output));
    assert!(stderr(&output).contains("E-CLI-UNAVAILABLE"));
    let yaml = stdout(&output);
    assert_contract_report(&yaml);
    assert!(yaml.contains("  target: .\n"));
    assert!(yaml.contains("  model:\n    id: xfd-skeleton-0.8.0\n    nodes: 1\n"));
    assert!(yaml.contains("  analysis: partial\n  measurement: unavailable\n"));
    let absolute_leak = dir.path().display().to_string();
    assert!(!yaml.contains(&absolute_leak));
}

#[test]
fn analyze_is_byte_deterministic_and_thread_independent() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/App.tsx"), b"export default 1;\n").unwrap();

    let first = run_in(dir.path(), &["analyze", ".", "--deterministic"]);
    let second = run_in(dir.path(), &["analyze", ".", "--deterministic"]);
    let threaded = run_in(
        dir.path(),
        &["analyze", ".", "--deterministic", "--max-threads", "4"],
    );
    // 无事实输入：报告仍逐字节确定，但退出码为 5（不可分析，设计 §4.6）。
    assert_eq!(first.status.code(), Some(5));
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(first.stdout, threaded.stdout);
}

#[test]
fn analyze_content_change_changes_run_id() {
    let dir = TempDir::new();
    fs::write(dir.path().join("a.ts"), b"one").unwrap();
    let before = run_id(&stdout(&run_in(dir.path(), &["analyze", "."])));
    fs::write(dir.path().join("a.ts"), b"two").unwrap();
    let after = run_id(&stdout(&run_in(dir.path(), &["analyze", "."])));
    assert_ne!(before, after);
}

#[test]
fn analyze_json_matches_yaml_values() {
    let dir = TempDir::new();
    fs::write(dir.path().join("x.ts"), b"x").unwrap();
    let yaml = stdout(&run_in(dir.path(), &["analyze", "."]));
    let json_output = run_in(dir.path(), &["analyze", ".", "--format", "json"]);
    // 无事实输入 → 退出码 5；JSON 内容仍按 C-1 输出并与 YAML 同值。
    assert_eq!(json_output.status.code(), Some(5));
    let json = stdout(&json_output);

    let mut last = 0;
    for key in TOP_LEVEL_ORDER {
        let needle = format!("\"{key}\"");
        let position = json.find(&needle).unwrap_or_else(|| panic!("{key} missing in {json}"));
        assert!(position >= last, "key order broken at {key}");
        last = position;
    }
    assert!(json.contains("\"offline\":true"));
    assert!(json.contains("\"findings\":[]"));
    assert!(json.contains("\"analysis\":\"partial\""));
    assert!(json.contains("\"degraded_reason\":\"pyagent_unavailable\""));
    assert!(json.ends_with("}\n"));

    let yaml_id = run_id(&yaml);
    let position = json.find(&yaml_id).expect("same run.id in JSON output");
    assert!(position > 0);
}

#[test]
fn analyze_runs_with_empty_environment() {
    let dir = TempDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_xfast"))
        .args(["analyze", "."])
        .current_dir(dir.path())
        .env_clear()
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(5));
    assert_contract_report(&stdout(&output));
}

#[test]
fn contract_missing_explicit_exits_66() {
    let dir = TempDir::new();
    let output = run_in(
        dir.path(),
        &["analyze", ".", "--contract", "no-such-contract.json"],
    );
    assert_eq!(output.status.code(), Some(66));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("E-C5-09"));
}

#[test]
fn contract_unparsable_exits_64() {
    let dir = TempDir::new();
    fs::write(dir.path().join("bad.json"), b"{not json").unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--contract", "bad.json"]);
    assert_eq!(output.status.code(), Some(64));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("E-C5-07"));
}

#[test]
fn contract_missing_required_field_exits_64() {
    let dir = TempDir::new();
    let text = MINIMAL_CONTRACT.replace("\"scope\": {\"forbidden_paths\": [\"spec/**\", \"licenses/**\"]}", "\"scope\": {\"forbidden_paths\": []}");
    fs::write(dir.path().join("empty-forbidden.json"), text).unwrap();
    let output = run_in(
        dir.path(),
        &["analyze", ".", "--contract", "empty-forbidden.json"],
    );
    assert_eq!(output.status.code(), Some(64));
    assert!(stderr(&output).contains("forbidden_paths"));
}

#[test]
fn contract_version_mismatch_exits_65() {
    let dir = TempDir::new();
    let text = MINIMAL_CONTRACT.replace("\"1.0\"", "\"1.1\"");
    fs::write(dir.path().join("v11.json"), text).unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--contract", "v11.json"]);
    assert_eq!(output.status.code(), Some(65));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("E-C5-08"));
}

#[test]
fn contract_valid_keeps_analyze_exit_zero() {
    let dir = TempDir::new();
    fs::write(dir.path().join("ok.json"), MINIMAL_CONTRACT).unwrap();
    // 给出事实输入使分析可跑（否则无事实 → 退出码 5，见设计 §4.6）。
    fs::write(dir.path().join("facts.tsv"), b"*\trepo.build.framework\tnext\n").unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--contract", "ok.json"]);
    assert_eq!(output.status.code(), Some(0), "stderr={}", stderr(&output));
    // 事实模式下顶层键序含可选键 environment（C-1 允许），故只校验骨架公共部分。
    let yaml = stdout(&output);
    assert!(yaml.starts_with("schema_version: 1\n"));
    assert!(yaml.contains("findings: []\n"));
    assert!(yaml.ends_with("suppressed: []\n"));
}

#[test]
fn contract_autolocated_in_target_is_enforced() {
    let valid = TempDir::new();
    fs::write(valid.path().join("xfast.project.json"), MINIMAL_CONTRACT).unwrap();
    fs::write(valid.path().join("facts.tsv"), b"*\trepo.build.framework\tnext\n").unwrap();
    let ok = run_in(valid.path(), &["analyze", "."]);
    assert_eq!(ok.status.code(), Some(0), "stderr={}", stderr(&ok));

    let invalid = TempDir::new();
    let text = MINIMAL_CONTRACT.replace("\"1.0\"", "\"2.0\"");
    fs::write(invalid.path().join("xfast.project.json"), text).unwrap();
    let failed = run_in(invalid.path(), &["analyze", "."]);
    assert_eq!(failed.status.code(), Some(65));
    assert!(stdout(&failed).is_empty());
}

#[test]
fn contract_env_var_is_enforced() {
    let dir = TempDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_xfast"))
        .args(["analyze", "."])
        .current_dir(dir.path())
        .env("XFAST_CONTRACT", "missing-from-env.json")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(66));
    assert!(stderr(&output).contains("E-C5-09"));
}

#[test]
fn licenses_prints_six_offline_declarations() {
    let dir = TempDir::new();
    let default_output = run_in(dir.path(), &["licenses"]);
    assert_eq!(default_output.status.code(), Some(0));
    let text = stdout(&default_output);
    assert_eq!(
        text.lines().filter(|line| line.starts_with("## ")).count(),
        6
    );
    assert_eq!(text.matches(" MIT \u{2014} ").count(), 5);
    assert!(text.contains("## 6/6 PSF-2.0"));
    assert!(text.contains("MIT-ADDY-2025.txt"));
    assert!(text.contains("7676817c12a1317454ae3898a0c5c1eacf5dd3d5"));
    assert!(text.contains("permission notice shall be included"));
    assert!(!text.contains("http://"));
    assert!(!text.contains("https://"));

    let explicit = run_in(dir.path(), &["licenses", "--format", "text"]);
    assert_eq!(explicit.status.code(), Some(0));
    assert_eq!(explicit.stdout, default_output.stdout);
}

#[test]
fn analyze_absolute_target_is_reported_relative() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("tree")).unwrap();
    fs::write(dir.path().join("tree/a.py"), b"print(1)\n").unwrap();
    let absolute = dir.path().join("tree");
    let output = run_in(
        dir.path(),
        &["analyze", absolute.to_str().unwrap()],
    );
    // 无事实输入 → 不可分析（退出码 5），报告里的 target 仍按相对路径输出。
    assert_eq!(output.status.code(), Some(5));
    let yaml = stdout(&output);
    assert!(yaml.contains("  target: tree\n"), "{yaml}");
    assert!(!yaml.contains(dir.path().to_str().unwrap()));
}
