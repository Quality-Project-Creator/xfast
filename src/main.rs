mod cli;
mod contract;
mod extract;
mod facts;
mod json;
mod licenses;
mod report;
mod rules;
mod scan;
mod sha256;
mod yaml;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use cli::{EXIT_TARGET, EXIT_UNAVAILABLE};

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let command = match cli::parse(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("xfast: error: {error}");
            eprintln!();
            eprintln!("{}", cli::USAGE);
            return cli::EXIT_USAGE;
        }
    };

    match command {
        cli::Command::Version => {
            println!("{}", report::version_line());
            cli::EXIT_OK
        }
        cli::Command::Help => {
            print!("{}", cli::USAGE);
            cli::EXIT_OK
        }
        cli::Command::Licenses => {
            licenses::print();
            cli::EXIT_OK
        }
        cli::Command::Analyze(args) => analyze(&args),
    }
}

fn analyze(args: &cli::AnalyzeArgs) -> i32 {
    match fs::metadata(&args.target) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            return fail(
                EXIT_TARGET,
                format!("E-CLI-TARGET not a directory: {}", args.target.display()),
            )
        }
        Err(error) => {
            return fail(
                EXIT_TARGET,
                format!(
                    "E-CLI-TARGET cannot access {}: {error}",
                    args.target.display()
                ),
            )
        }
    }

    if let Err(error) = contract::load(args.contract.as_deref(), &args.target) {
        return fail(error.exit_code(), error);
    }

    let report = match build_report(args) {
        Ok(report) => report,
        Err((code, message)) => return fail(code, message),
    };
    let rendered = match args.format {
        cli::Format::Yaml => yaml::render(&report),
        cli::Format::Json => json::render(&report),
    };
    write_stdout(&rendered);

    // 设计 §4.6：无事实输入 → 规则引擎跑不起来 = 关键能力不可用（退出码 5）。
    // 报告仍按 C-1 输出（findings: []），以便与「分析通过且 0 findings」区分开。
    if !report.analyzable {
        eprintln!(
            "xfast: error: E-CLI-UNAVAILABLE {} has no analyzable fact input (use --facts or --extract)",
            args.target.display()
        );
        return cli::EXIT_UNAVAILABLE;
    }

    if exceeds(args.fail_on, &report) {
        cli::EXIT_FINDINGS
    } else {
        cli::EXIT_OK
    }
}

/// 事实模式（`--facts`，或目标目录内自带 `facts.tsv`）→ 规则引擎；
/// 否则保持契约预览骨架：只做契约闸与指纹，`findings: []`。
fn build_report(args: &cli::AnalyzeArgs) -> Result<report::Report, (i32, String)> {
    // 显式 `--facts` > `--extract` > 目标目录自带的 facts.tsv > 契约预览骨架。
    let facts_path = match &args.facts {
        Some(path) => Some(path.clone()),
        None if args.extract => None,
        None => {
            let auto = args.target.join("facts.tsv");
            if auto.is_file() {
                Some(auto)
            } else {
                None
            }
        }
    };

    let facts_path = match facts_path {
        Some(path) => path,
        None => {
            if args.extract {
                let source_root = source_root(&args.target);
                let extracted = extract::extract(&source_root);
                eprintln!(
                    "xfast: note: --extract facts are heuristic/partial ({} files, {} facts, no AST); use --facts for authoritative input",
                    extracted.files, extracted.keys
                );
                let store = facts::Store::parse(&extracted.facts);
                let (findings, suppressed) =
                    rules::collect_with_reviews(&source_root, &store, &extracted.reviews)
                        .map_err(|message| (EXIT_UNAVAILABLE, message))?;
                let mut report = report::build_facts(
                    report::source_target(&args.target, &source_root),
                    run_digest(&extracted.facts),
                    findings,
                    suppressed,
                );
                // 抽取到 0 个源文件 = 没有可分析的输入，同样落到「不可分析」。
                report.analyzable = extracted.files > 0;
                return Ok(report);
            }
            let digest = scan::digest(&args.target).map_err(|error| {
                (
                    EXIT_TARGET,
                    format!("E-CLI-SCAN cannot scan {}: {error}", args.target.display()),
                )
            })?;
            return Ok(report::build(
                &report::normalize_target(&args.target),
                digest,
            ));
        }
    };

    let facts_text = fs::read_to_string(&facts_path).map_err(|error| {
        (
            EXIT_TARGET,
            format!("E-CLI-FACTS cannot read {}: {error}", facts_path.display()),
        )
    })?;
    let source_root = source_root(&args.target);
    let store = facts::Store::parse(&facts_text);
    let (findings, suppressed) = rules::collect(&source_root, &store)
        .map_err(|message| (EXIT_UNAVAILABLE, message))?;
    let digest = run_digest(&facts_text);
    Ok(report::build_facts(
        report::source_target(&args.target, &source_root),
        digest,
        findings,
        suppressed,
    ))
}

/// fixture 布局把源码放在 `input/` 下；否则源根就是被分析目录本身。
fn source_root(target: &Path) -> PathBuf {
    let input = target.join("input");
    if input.is_dir() {
        input
    } else {
        target.to_path_buf()
    }
}

/// `run.id` 口径逐字沿用规则引擎：facts 文本逐行 trim 后做 SHA-256。
///
/// 注意：v0 引擎里「再叠加源文件内容」的分支实际不可达（它用事实键当路径去
/// `join`，永远读失败），因此黄金样本的 `run.id` 只覆盖事实文本。为保证
/// 与已冻结黄金逐字节一致，这里复刻同一口径；修复该分支会改变 `run.id`
/// 基线，需走 CR（见 REPORT.md「待裁决」）。
fn run_digest(facts_text: &str) -> [u8; 32] {
    let mut hasher = sha256::Sha256::new();
    for line in facts_text.lines() {
        hasher.update(line.trim().as_bytes());
        hasher.update(b"\n");
    }
    hasher.finalize()
}

fn exceeds(threshold: cli::FailOn, report: &report::Report) -> bool {
    let threshold = threshold.rank();
    threshold > 0
        && report
            .findings
            .iter()
            .any(|finding| severity_rank(finding.severity()) >= threshold)
}

fn severity_rank(severity: &str) -> u8 {
    match severity {
        "critical" => 4,
        "high" => 3,
        "medium" => 2,
        "low" => 1,
        _ => 0,
    }
}

fn write_stdout(text: &str) {
    let mut stdout = std::io::stdout();
    let _ = stdout.write_all(text.as_bytes());
    let _ = stdout.flush();
}

fn fail(code: i32, message: impl std::fmt::Display) -> i32 {
    eprintln!("xfast: error: {message}");
    code
}
