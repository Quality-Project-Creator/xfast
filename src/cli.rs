//! 命令行解析（仅标准库）。退出码语义见 design §4.6 与 C-5 错误码表。

use std::ffi::OsString;
use std::path::PathBuf;

pub const EXIT_OK: i32 = 0;
pub const EXIT_FINDINGS: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_TARGET: i32 = 3;
/// 设计 §4.6：关键能力不可用且未被允许降级（无事实输入，规则引擎无法运行）。
pub const EXIT_UNAVAILABLE: i32 = 5;
pub const EXIT_CONTRACT_INVALID: i32 = 64;
pub const EXIT_CONTRACT_VERSION: i32 = 65;
pub const EXIT_CONTRACT_MISSING: i32 = 66;

pub const USAGE: &str = "\
USAGE:
    xfast <COMMAND> [OPTIONS]

COMMANDS:
    analyze <path>     emit an English YAML v1 report for <path>
    licenses           print the bundled third-party license declarations
    version            print version information

OPTIONS:
    -h, --help         print this help
    -V, --version      print version information

analyze options:
    --format <yaml|json>   output format (default: yaml)
    --contract <path>      project contract file; failures exit 64/65/66
    --facts <path>         fact vector (facts.tsv); enables the 12-rule engine
    --extract              heuristic/partial TSX fact extraction when no facts file exists
    --fail-on <level>      exit 1 when a finding reaches none|critical|high|medium|low
    --deterministic        accepted; output is always deterministic
    --max-threads <n>      accepted; analysis is single-threaded

licenses options:
    --format text          accepted; the only supported format
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Yaml,
    Json,
}

/// `--fail-on` 阈值；`none`（默认）表示 findings 不影响退出码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailOn {
    None,
    Critical,
    High,
    Medium,
    Low,
}

impl FailOn {
    pub fn rank(self) -> u8 {
        match self {
            FailOn::None => 0,
            FailOn::Low => 1,
            FailOn::Medium => 2,
            FailOn::High => 3,
            FailOn::Critical => 4,
        }
    }

    pub fn parse(value: &str) -> Option<FailOn> {
        Some(match value {
            "none" => FailOn::None,
            "critical" => FailOn::Critical,
            "high" => FailOn::High,
            "medium" => FailOn::Medium,
            "low" => FailOn::Low,
            _ => return None,
        })
    }
}

#[derive(Debug)]
pub struct AnalyzeArgs {
    pub target: PathBuf,
    pub format: Format,
    pub contract: Option<PathBuf>,
    pub facts: Option<PathBuf>,
    pub extract: bool,
    pub fail_on: FailOn,
}

#[derive(Debug)]
pub enum Command {
    Version,
    Help,
    Licenses,
    Analyze(AnalyzeArgs),
}

#[derive(Debug)]
pub struct UsageError(pub String);

impl std::fmt::Display for UsageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub fn parse<I>(args: I) -> Result<Command, UsageError>
where
    I: Iterator<Item = OsString>,
{
    let mut args = args.map(|a| a.to_string_lossy().into_owned());
    let command = match args.next() {
        None => return Ok(Command::Version),
        Some(c) => c,
    };
    match command.as_str() {
        "version" | "--version" | "-V" => Ok(Command::Version),
        "help" | "--help" | "-h" => Ok(Command::Help),
        "licenses" => parse_licenses(args),
        "analyze" => parse_analyze(args),
        other if other.starts_with('-') => Err(UsageError(format!("unknown option '{other}'"))),
        other => Err(UsageError(format!("unknown command '{other}'"))),
    }
}

fn parse_licenses<I>(mut args: I) -> Result<Command, UsageError>
where
    I: Iterator<Item = String>,
{
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--format" => match args.next().as_deref() {
                Some("text") => {}
                Some(other) => {
                    return Err(UsageError(format!(
                        "unsupported licenses format '{other}' (expected 'text')"
                    )))
                }
                None => return Err(UsageError("option '--format' requires a value".to_string())),
            },
            other => return Err(UsageError(format!("unknown licenses option '{other}'"))),
        }
    }
    Ok(Command::Licenses)
}

fn parse_analyze<I>(mut args: I) -> Result<Command, UsageError>
where
    I: Iterator<Item = String>,
{
    let mut target: Option<PathBuf> = None;
    let mut format = Format::Yaml;
    let mut contract: Option<PathBuf> = None;
    let mut facts: Option<PathBuf> = None;
    let mut extract = false;
    let mut fail_on = FailOn::None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--format" => {
                let value = args
                    .next()
                    .ok_or_else(|| UsageError("option '--format' requires a value".to_string()))?;
                format = match value.as_str() {
                    "yaml" => Format::Yaml,
                    "json" => Format::Json,
                    other => {
                        return Err(UsageError(format!(
                            "unsupported format '{other}' (expected 'yaml' or 'json')"
                        )))
                    }
                };
            }
            "--contract" => {
                let value = args
                    .next()
                    .ok_or_else(|| UsageError("option '--contract' requires a value".to_string()))?;
                if value.is_empty() {
                    return Err(UsageError("option '--contract' requires a value".to_string()));
                }
                contract = Some(PathBuf::from(value));
            }
            "--facts" => {
                let value = args
                    .next()
                    .ok_or_else(|| UsageError("option '--facts' requires a value".to_string()))?;
                if value.is_empty() {
                    return Err(UsageError("option '--facts' requires a value".to_string()));
                }
                facts = Some(PathBuf::from(value));
            }
            "--extract" => extract = true,
            "--fail-on" => {
                let value = args
                    .next()
                    .ok_or_else(|| UsageError("option '--fail-on' requires a value".to_string()))?;
                fail_on = FailOn::parse(&value).ok_or_else(|| {
                    UsageError(format!(
                        "unsupported --fail-on level '{value}' (expected none/critical/high/medium/low)"
                    ))
                })?;
            }
            // 仅为 CLI 兼容而接受：分析本身固定单线程且逐字节确定。
            "--deterministic" => {}
            "--max-threads" => {
                let value = args
                    .next()
                    .ok_or_else(|| UsageError("option '--max-threads' requires a value".to_string()))?;
                match value.parse::<usize>() {
                    Ok(n) if n >= 1 => {}
                    _ => {
                        return Err(UsageError(format!(
                            "invalid value '{value}' for '--max-threads' (expected an integer >= 1)"
                        )))
                    }
                }
            }
            other if other.starts_with('-') => {
                return Err(UsageError(format!("unknown analyze option '{other}'")))
            }
            positional => {
                if target.is_some() {
                    return Err(UsageError(format!(
                        "analyze accepts exactly one target path, got extra '{positional}'"
                    )));
                }
                target = Some(PathBuf::from(positional));
            }
        }
    }

    let target = target.ok_or_else(|| UsageError("analyze requires a target path".to_string()))?;
    Ok(Command::Analyze(AnalyzeArgs { target, format, contract, facts, extract, fail_on }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(args: &[&str]) -> Result<Command, UsageError> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn no_args_prints_version() {
        assert!(matches!(parse_str(&[]), Ok(Command::Version)));
    }

    #[test]
    fn analyze_requires_target() {
        assert!(parse_str(&["analyze"]).is_err());
    }

    #[test]
    fn analyze_rejects_two_targets() {
        assert!(parse_str(&["analyze", "a", "b"]).is_err());
    }

    #[test]
    fn analyze_rejects_unknown_option() {
        assert!(parse_str(&["analyze", "--bogus"]).is_err());
    }

    #[test]
    fn analyze_accepts_flags() {
        match parse_str(&[
            "analyze",
            "tests/fixtures",
            "--format",
            "json",
            "--deterministic",
            "--max-threads",
            "4",
        ]) {
            Ok(Command::Analyze(args)) => {
                assert_eq!(args.format, Format::Json);
                assert_eq!(args.target, PathBuf::from("tests/fixtures"));
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn licenses_accepts_text_format() {
        assert!(matches!(
            parse_str(&["licenses", "--format", "text"]),
            Ok(Command::Licenses)
        ));
        assert!(parse_str(&["licenses", "--format", "yaml"]).is_err());
    }
}
