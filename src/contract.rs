//! C-5 project-contract 闸：locate → parse → 最小 schema 校验 → 版本闸。
//! 退出码：64 无效 / 65 版本不匹配 / 66 找不到。语义校验 VR1–VR7 未实现（C-5 仍为 draft）。

use std::env;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cli::{
    EXIT_CONTRACT_INVALID, EXIT_CONTRACT_MISSING, EXIT_CONTRACT_VERSION, EXIT_UNAVAILABLE,
};
use crate::json::{self, Json};

pub const CONTRACT_FILE_NAME: &str = "xfast.project.json";
pub const SUPPORTED_SCHEMA_VERSION: &str = "1.0";

const TOP_LEVEL_KEYS: [&str; 9] = [
    "schema_version",
    "project",
    "commands",
    "entrypoints",
    "bench",
    "scope",
    "constraints",
    "baseline",
    "metadata",
];

const LANGUAGES: [&str; 6] = ["rust", "python", "ts", "go", "java", "mixed"];
const ENTRYPOINT_KINDS: [&str; 5] = ["cli", "http", "lib", "worker", "bench"];

#[derive(Debug, PartialEq, Eq)]
pub enum ContractError {
    NotFound(String),
    Unreadable(String, String),
    Invalid(String),
    VersionMismatch(String, String),
    /// 解析器上限（输入大小 / 嵌套深度）被触发：按设计 §4.6 退出码 5。
    TooComplex(String),
}

impl ContractError {
    pub fn exit_code(&self) -> i32 {
        match self {
            ContractError::NotFound(_) => EXIT_CONTRACT_MISSING,
            ContractError::VersionMismatch(_, _) => EXIT_CONTRACT_VERSION,
            ContractError::Unreadable(_, _) | ContractError::Invalid(_) => EXIT_CONTRACT_INVALID,
            ContractError::TooComplex(_) => EXIT_UNAVAILABLE,
        }
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContractError::NotFound(path) => {
                write!(f, "E-C5-09 contract not found: {path}")
            }
            ContractError::Unreadable(path, reason) => {
                write!(f, "E-C5-07 cannot read contract {path}: {reason}")
            }
            ContractError::Invalid(detail) => {
                write!(f, "E-C5-07 invalid contract: {detail}")
            }
            ContractError::VersionMismatch(path, found) => write!(
                f,
                "E-C5-08 unsupported contract schema_version '{found}' in {path} (expected '{SUPPORTED_SCHEMA_VERSION}')"
            ),
            ContractError::TooComplex(detail) => {
                write!(f, "E-C5-10 contract input exceeds parser limits: {detail}")
            }
        }
    }
}

/// 契约读取优先级（安全审计 P2，不得反转）：
/// 显式 `--contract` > `XFAST_CONTRACT` 环境变量 > 目标目录 `xfast.project.json` > cwd `xfast.project.json`。
/// 显式/环境变量一旦给出就必须生效（缺失即 66），不回退到目标目录或 cwd。
pub fn load(explicit: Option<&Path>, target: &Path) -> Result<(), ContractError> {
    if let Some(path) = explicit {
        return read_and_validate(path);
    }
    if let Some(value) = env::var_os("XFAST_CONTRACT") {
        return read_and_validate(Path::new(&value));
    }
    for candidate in [
        target.join(CONTRACT_FILE_NAME),
        PathBuf::from(CONTRACT_FILE_NAME),
    ] {
        if candidate.is_file() {
            return read_and_validate(&candidate);
        }
    }
    Ok(())
}

fn read_and_validate(path: &Path) -> Result<(), ContractError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(ContractError::NotFound(path.display().to_string()))
        }
        Err(error) => {
            return Err(ContractError::Unreadable(
                path.display().to_string(),
                error.to_string(),
            ))
        }
    };
    let value = json::parse(&text).map_err(|reason| match reason {
        json::ParseError::Limit(detail) => {
            ContractError::TooComplex(format!("{}: {detail}", path.display()))
        }
        json::ParseError::Syntax(detail) => {
            ContractError::Invalid(format!("{}: {detail}", path.display()))
        }
    })?;
    validate(&value).map_err(|failure| match failure {
        ValidationFailure::Invalid(detail) => {
            ContractError::Invalid(format!("{}: {detail}", path.display()))
        }
        ValidationFailure::Version(found) => {
            ContractError::VersionMismatch(path.display().to_string(), found)
        }
    })
}

#[derive(Debug, PartialEq, Eq)]
enum ValidationFailure {
    Invalid(String),
    Version(String),
}

fn validate(value: &Json) -> Result<(), ValidationFailure> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid("root must be a JSON object"))?;

    if let Some((key, _)) = object
        .iter()
        .find(|(key, _)| !TOP_LEVEL_KEYS.contains(&key.as_str()))
    {
        return Err(invalid(&format!("unexpected top-level key '{key}'")));
    }

    let schema_version = object
        .iter()
        .find(|(key, _)| key == "schema_version")
        .map(|(_, value)| value)
        .ok_or_else(|| invalid("missing required key 'schema_version'"))?
        .as_str()
        .ok_or_else(|| invalid("'schema_version' must be a string"))?;
    if schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(ValidationFailure::Version(schema_version.to_string()));
    }

    for key in ["project", "commands", "entrypoints", "scope"] {
        require(object, key)?;
    }

    let project = require_object(object, "project")?;
    require_string(project, "id")?;
    require_string(project, "root")?;
    let language = require_string(project, "language")?;
    if !LANGUAGES.contains(&language) {
        return Err(invalid(&format!(
            "'project.language' must be one of rust/python/ts/go/java/mixed, got '{language}'"
        )));
    }

    let commands = require_object(object, "commands")?;
    require_object(commands, "build")?;
    require_object(commands, "test")?;

    let entrypoints = require_array(object, "entrypoints")?;
    if entrypoints.is_empty() {
        return Err(invalid("'entrypoints' must contain at least one entry"));
    }
    for (index, entry) in entrypoints.iter().enumerate() {
        let entry = entry
            .as_object()
            .ok_or_else(|| invalid(&format!("'entrypoints[{index}]' must be an object")))?;
        require_string(entry, "path")
            .map_err(|_| invalid(&format!("'entrypoints[{index}].path' must be a string")))?;
        let kind = require_string(entry, "kind")
            .map_err(|_| invalid(&format!("'entrypoints[{index}].kind' must be a string")))?;
        if !ENTRYPOINT_KINDS.contains(&kind) {
            return Err(invalid(&format!(
                "'entrypoints[{index}].kind' must be one of cli/http/lib/worker/bench, got '{kind}'"
            )));
        }
    }

    let scope = require_object(object, "scope")?;
    let forbidden = require_array(scope, "forbidden_paths")?;
    if forbidden.is_empty() {
        return Err(invalid("'scope.forbidden_paths' must not be empty"));
    }
    if forbidden.iter().any(|item| item.as_str().is_none()) {
        return Err(invalid(
            "'scope.forbidden_paths' must contain only strings",
        ));
    }

    Ok(())
}

fn invalid(message: &str) -> ValidationFailure {
    ValidationFailure::Invalid(message.to_string())
}

fn require<'a>(
    object: &'a [(String, Json)],
    key: &str,
) -> Result<&'a Json, ValidationFailure> {
    object
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
        .ok_or_else(|| invalid(&format!("missing required key '{key}'")))
}

fn require_object<'a>(
    object: &'a [(String, Json)],
    key: &str,
) -> Result<&'a [(String, Json)], ValidationFailure> {
    require(object, key)?
        .as_object()
        .ok_or_else(|| invalid(&format!("'{key}' must be an object")))
}

fn require_array<'a>(
    object: &'a [(String, Json)],
    key: &str,
) -> Result<&'a [Json], ValidationFailure> {
    require(object, key)?
        .as_array()
        .ok_or_else(|| invalid(&format!("'{key}' must be an array")))
}

fn require_string<'a>(
    object: &'a [(String, Json)],
    key: &str,
) -> Result<&'a str, ValidationFailure> {
    require(object, key)?
        .as_str()
        .ok_or_else(|| invalid(&format!("'{key}' must be a string")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"{
        "schema_version": "1.0",
        "project": {"id": "demo", "root": ".", "language": "ts"},
        "commands": {
            "build": {"cmd": "npm run build"},
            "test": {"cmd": "npm test"}
        },
        "entrypoints": [{"path": "src/index.ts", "kind": "lib"}],
        "scope": {"forbidden_paths": ["spec/**"]}
    }"#;

    fn parse_contract(text: &str) -> Json {
        json::parse(text).unwrap()
    }

    #[test]
    fn accepts_minimal_contract() {
        assert_eq!(validate(&parse_contract(MINIMAL)), Ok(()));
    }

    #[test]
    fn rejects_version_mismatch() {
        let text = MINIMAL.replace("\"1.0\"", "\"1.1\"");
        assert_eq!(
            validate(&parse_contract(&text)),
            Err(ValidationFailure::Version("1.1".to_string()))
        );
    }

    #[test]
    fn rejects_empty_forbidden_paths() {
        let text = MINIMAL.replace("[\"spec/**\"]", "[]");
        assert!(matches!(
            validate(&parse_contract(&text)),
            Err(ValidationFailure::Invalid(_))
        ));
    }

    #[test]
    fn rejects_missing_commands_build() {
        let text = MINIMAL.replace("\"build\": {\"cmd\": \"npm run build\"},", "");
        assert!(matches!(
            validate(&parse_contract(&text)),
            Err(ValidationFailure::Invalid(_))
        ));
    }

    #[test]
    fn rejects_unknown_top_level_key() {
        let text = MINIMAL.replace("{", "{\"extra\": 1,");
        assert!(matches!(
            validate(&parse_contract(&text)),
            Err(ValidationFailure::Invalid(message)) if message.contains("extra")
        ));
    }

    #[test]
    fn rejects_invalid_entrypoint_kind() {
        let text = MINIMAL.replace("\"lib\"", "\"binary\"");
        assert!(matches!(
            validate(&parse_contract(&text)),
            Err(ValidationFailure::Invalid(message)) if message.contains("kind")
        ));
    }
}
