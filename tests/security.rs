//! 安全审计 P1/P2 回归：路径穿越、JSON 上限/重复键、YAML 控制字符、契约优先级。

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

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
        let path = std::env::temp_dir().join(format!("xfast-sec-{}-{}", std::process::id(), id));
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
        .env_remove("XFAST_CONTRACT")
        .output()
        .expect("failed to spawn xfast")
}

fn run_in_env(cwd: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xfast"));
    command.args(args).current_dir(cwd).env_remove("XFAST_CONTRACT");
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("failed to spawn xfast")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is not UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// 构造一个会命中 R1 的 facts 行组（含 repo 作用域）。
fn facts_for(file: &str) -> String {
    format!(
        "*\trepo.build.framework\tnext\n{file}\tjs.async.await_count\t3\n{file}\tjs.await.sequence_independent\ttrue\n{file}\tjs.await.has_dependency\tfalse\n"
    )
}

fn anchor_secret() -> &'static str {
    "// xfast-expect: react.async.parallel\nexport default 1\n"
}

// ---------------------------------------------------------------- P1 path traversal

#[test]
fn rejects_absolute_and_parent_traversal_fact_paths() {
    let target = TempDir::new();
    fs::create_dir_all(target.path().join("input")).unwrap();
    // 源根之外的“秘密”文件，带锚点注释：修复前 locate 会读它并把 line 变成 2。
    fs::write(target.path().join("secret.ts"), anchor_secret()).unwrap();
    let absolute = target.path().join("secret.ts");
    let absolute = absolute.to_str().unwrap().to_string();

    for (label, file) in [
        ("abs_passwd", "/etc/passwd".to_string()),
        ("parent_passwd", "../../etc/passwd".to_string()),
        ("parent_secret", "../secret.ts".to_string()),
        ("abs_secret", absolute),
    ] {
        fs::write(target.path().join("facts.tsv"), facts_for(&file)).unwrap();
        let output = run_in(target.path(), &["analyze", "."]);
        assert_eq!(
            output.status.code(),
            Some(5),
            "{label}: stderr={}",
            stderr(&output)
        );
        assert!(stdout(&output).is_empty(), "{label}: stdout must be empty");
        let error = stderr(&output);
        assert!(error.contains("E-CLI-FACTS-INVALID"), "{label}: {error}");
        assert!(
            !error.contains("root:x:") && !error.contains("/bin/"),
            "{label}: leaked passwd content"
        );
        assert!(
            !error.contains("xfast-expect"),
            "{label}: leaked secret file content"
        );
    }
}

#[test]
fn rejects_windows_drive_and_unc_fact_paths() {
    let target = TempDir::new();
    fs::create_dir_all(target.path().join("input")).unwrap();
    for file in [
        "C:\\Windows\\system.ini",
        "C:/secret.ts",
        "\\\\server\\share\\secret.ts",
        "..\\secret.ts",
    ] {
        fs::write(target.path().join("facts.tsv"), facts_for(file)).unwrap();
        let output = run_in(target.path(), &["analyze", "."]);
        assert_eq!(output.status.code(), Some(5), "{file}");
        assert!(stdout(&output).is_empty(), "{file}");
        assert!(stderr(&output).contains("E-CLI-FACTS-INVALID"), "{file}");
    }
}

#[cfg(unix)]
#[test]
fn rejects_symlink_escape_from_source_root() {
    let target = TempDir::new();
    fs::create_dir_all(target.path().join("input/app")).unwrap();
    fs::write(target.path().join("outside.ts"), anchor_secret()).unwrap();
    std::os::unix::fs::symlink(
        target.path().join("outside.ts"),
        target.path().join("input/app/page.tsx"),
    )
    .unwrap();
    fs::write(target.path().join("facts.tsv"), facts_for("app/page.tsx")).unwrap();

    let output = run_in(target.path(), &["analyze", "."]);
    assert_eq!(output.status.code(), Some(5), "stderr={}", stderr(&output));
    assert!(stdout(&output).is_empty());
    let error = stderr(&output);
    assert!(error.contains("E-CLI-FACTS-INVALID"), "{error}");
    assert!(!error.contains("xfast-expect"), "{error}");
}

#[cfg(unix)]
#[test]
fn allows_symlink_that_stays_inside_source_root() {
    let target = TempDir::new();
    fs::create_dir_all(target.path().join("input/app")).unwrap();
    fs::write(target.path().join("input/app/real.tsx"), anchor_secret()).unwrap();
    std::os::unix::fs::symlink(
        target.path().join("input/app/real.tsx"),
        target.path().join("input/app/alias.tsx"),
    )
    .unwrap();
    fs::write(target.path().join("facts.tsv"), facts_for("app/alias.tsx")).unwrap();

    let output = run_in(target.path(), &["analyze", "."]);
    assert_eq!(output.status.code(), Some(0), "stderr={}", stderr(&output));
    let yaml = stdout(&output);
    assert!(yaml.contains("      file: app/alias.tsx\n"));
    assert!(yaml.contains("      line: 2\n"));
}

// ---------------------------------------------------------------- P2 JSON limits / duplicate keys

#[test]
fn deeply_nested_contract_json_fails_with_limit_error_not_crash() {
    let dir = TempDir::new();
    let deep = format!("{}{}", "[".repeat(200_000), "]".repeat(200_000));
    fs::write(dir.path().join("deep.json"), deep).unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--contract", "deep.json"]);
    assert_eq!(output.status.code(), Some(5), "stderr={}", stderr(&output));
    assert!(stdout(&output).is_empty());
    let error = stderr(&output);
    assert!(error.contains("E-C5-10"), "{error}");
    assert!(error.contains("depth"), "{error}");
}

#[test]
fn oversized_contract_json_fails_with_limit_error() {
    let dir = TempDir::new();
    let mut text = String::from("{\"a\":\"");
    text.push_str(&" ".repeat(1_100_000));
    text.push_str("\"}");
    fs::write(dir.path().join("big.json"), text).unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--contract", "big.json"]);
    assert_eq!(output.status.code(), Some(5), "stderr={}", stderr(&output));
    assert!(stdout(&output).is_empty());
    let error = stderr(&output);
    assert!(error.contains("E-C5-10"), "{error}");
    assert!(error.contains("limit"), "{error}");
}

#[test]
fn duplicate_keys_in_contract_are_rejected() {
    let dir = TempDir::new();
    let duplicate = MINIMAL_CONTRACT.replace(
        "\"schema_version\": \"1.0\",",
        "\"schema_version\": \"1.0\",\n  \"schema_version\": \"1.0\",",
    );
    fs::write(dir.path().join("dup.json"), duplicate).unwrap();
    let output = run_in(dir.path(), &["analyze", ".", "--contract", "dup.json"]);
    assert_eq!(output.status.code(), Some(64), "stderr={}", stderr(&output));
    assert!(stdout(&output).is_empty());
    let error = stderr(&output);
    assert!(error.contains("E-C5-07"), "{error}");
    assert!(error.contains("duplicate key"), "{error}");
}

// ---------------------------------------------------------------- P2 YAML control chars

#[test]
fn yaml_control_characters_are_escaped_and_parseable() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("input")).unwrap();
    fs::write(dir.path().join("facts.tsv"), facts_for("weird\u{1}.tsx")).unwrap();

    let output = run_in(dir.path(), &["analyze", "."]);
    assert_eq!(output.status.code(), Some(0), "stderr={}", stderr(&output));
    let yaml = stdout(&output);
    assert!(yaml.contains("file: \"weird\\x01.tsx\""), "{yaml}");
    assert!(
        !yaml.bytes().any(|byte| byte < 0x20 && byte != b'\n'),
        "raw control byte leaked into YAML"
    );

    // PyYAML 复验（环境无 python3/yaml 时跳过该断言并打印说明）。
    if let Ok(mut child) = Command::new("python3")
        .args(["-c", "import sys,yaml; yaml.safe_load(sys.stdin.read())"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(yaml.as_bytes())
            .unwrap();
        let checked = child.wait_with_output().unwrap();
        if checked.status.code() == Some(1)
            && String::from_utf8_lossy(&checked.stderr).contains("ModuleNotFoundError")
        {
            eprintln!("note: PyYAML unavailable, skipping external parse check");
        } else {
            assert!(
                checked.status.success(),
                "PyYAML rejected output: {}",
                String::from_utf8_lossy(&checked.stderr)
            );
        }
    } else {
        eprintln!("note: python3 unavailable, skipping external parse check");
    }
}

// ---------------------------------------------------------------- P2 contract precedence

fn write_valid(path: &Path) {
    fs::write(path, MINIMAL_CONTRACT).unwrap();
}

fn write_wrong_version(path: &Path) {
    fs::write(path, MINIMAL_CONTRACT.replace("\"1.0\"", "\"2.0\"")).unwrap();
}

#[test]
fn explicit_contract_beats_target_contract() {
    let target = TempDir::new();
    fs::write(target.path().join("facts.tsv"), "*\trepo.build.framework\tnext\n").unwrap();
    write_wrong_version(&target.path().join("xfast.project.json"));
    write_valid(&target.path().join("explicit.json"));

    let ok = run_in(target.path(), &["analyze", ".", "--contract", "explicit.json"]);
    assert_eq!(ok.status.code(), Some(0), "stderr={}", stderr(&ok));

    // 反向：目标有效但显式无效 → 显式必须生效（65），不得回退到目标。
    write_valid(&target.path().join("xfast.project.json"));
    write_wrong_version(&target.path().join("explicit.json"));
    let failed = run_in(target.path(), &["analyze", ".", "--contract", "explicit.json"]);
    assert_eq!(failed.status.code(), Some(65), "stderr={}", stderr(&failed));
}

#[test]
fn env_contract_beats_target_contract() {
    let target = TempDir::new();
    fs::write(target.path().join("facts.tsv"), "*\trepo.build.framework\tnext\n").unwrap();
    write_wrong_version(&target.path().join("xfast.project.json"));
    write_valid(&target.path().join("from-env.json"));

    let ok = run_in_env(
        target.path(),
        &["analyze", "."],
        &[("XFAST_CONTRACT", "from-env.json")],
    );
    assert_eq!(ok.status.code(), Some(0), "stderr={}", stderr(&ok));

    // 反向：目标有效但环境变量指向不存在的文件 → 66，不得回退到目标。
    write_valid(&target.path().join("xfast.project.json"));
    let missing = run_in_env(
        target.path(),
        &["analyze", "."],
        &[("XFAST_CONTRACT", "missing-env.json")],
    );
    assert_eq!(missing.status.code(), Some(66), "stderr={}", stderr(&missing));
}

#[test]
fn target_contract_beats_cwd_contract() {
    let cwd = TempDir::new();
    let target = cwd.path().join("sub");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("facts.tsv"), "*\trepo.build.framework\tnext\n").unwrap();

    // cwd 契约无效、目标契约有效 → 目标胜出（0）。
    write_wrong_version(&cwd.path().join("xfast.project.json"));
    write_valid(&target.join("xfast.project.json"));
    let ok = run_in(cwd.path(), &["analyze", "sub"]);
    assert_eq!(ok.status.code(), Some(0), "stderr={}", stderr(&ok));

    // cwd 契约有效、目标契约无效 → 目标胜出（65）。
    write_valid(&cwd.path().join("xfast.project.json"));
    write_wrong_version(&target.join("xfast.project.json"));
    let failed = run_in(cwd.path(), &["analyze", "sub"]);
    assert_eq!(failed.status.code(), Some(65), "stderr={}", stderr(&failed));
}

#[test]
fn explicit_contract_beats_env_contract() {
    let target = TempDir::new();
    fs::write(target.path().join("facts.tsv"), "*\trepo.build.framework\tnext\n").unwrap();
    write_valid(&target.path().join("explicit.json"));
    write_wrong_version(&target.path().join("env.json"));

    let ok = run_in_env(
        target.path(),
        &["analyze", ".", "--contract", "explicit.json"],
        &[("XFAST_CONTRACT", "env.json")],
    );
    assert_eq!(ok.status.code(), Some(0), "stderr={}", stderr(&ok));

    // 反向：显式无效、环境变量有效 → 显式胜出（65）。
    write_wrong_version(&target.path().join("explicit.json"));
    write_valid(&target.path().join("env.json"));
    let failed = run_in_env(
        target.path(),
        &["analyze", ".", "--contract", "explicit.json"],
        &[("XFAST_CONTRACT", "env.json")],
    );
    assert_eq!(failed.status.code(), Some(65), "stderr={}", stderr(&failed));
}
