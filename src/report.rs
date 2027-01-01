//! analyze 报告模型与固定常量。字段值必须可复现：不含时间戳、主机名或绝对路径。

use std::path::{Component, Path, PathBuf};

use crate::rules::{self, Finding, Suppressed};
use crate::sha256;

pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CAPACITY: &str = "contract-preview";
pub const CORPUS: &str = "performance-experts@1.0.3";
pub const CORPUS_LOCK_ID: &str = "a4ee09983071e475af2ef0937acf7c1fe704b5e9";
pub const MODEL_ID: &str = "xfd-skeleton-0.8.0";
pub const MODEL_NODES: u32 = 1;
pub const LEDGER_PATH: &str = ".xfast/ledger.yaml";

/// 只有事实向量输入才代表 React 栈已判定（F6-A5）。
pub const STACKS_FACTS: [&str; 1] = ["react"];

const MODEL_STUB: &str = "xfast skeleton model descriptor; no .xfd payload; id=xfd-skeleton-0.8.0";

/// 两种输入模式下 capabilities 的取值都在 C-1 枚举内，但语义不同：
/// 骨架扫描 = 只做契约闸与指纹（partial/unavailable）；规则引擎跑过 = 规则面 full、
/// 测量仍 degraded（没有运行时指标）。
pub struct Caps {
    pub analysis: &'static str,
    pub measurement: &'static str,
    pub degraded_reason: &'static str,
}

pub const CAPS_SKELETON: Caps = Caps {
    analysis: "partial",
    measurement: "unavailable",
    degraded_reason: "pyagent_unavailable",
};

pub const CAPS_RULES: Caps = Caps {
    analysis: "full",
    measurement: "degraded",
    degraded_reason: "no_runtime_metrics_imported",
};

pub struct Report {
    pub tool_version: &'static str,
    pub corpus: &'static str,
    pub run_id: String,
    pub target: String,
    pub stacks: &'static [&'static str],
    pub model_id: &'static str,
    pub model_nodes: u32,
    pub model_checksum: String,
    /// C-1 的 `environment` 是可选键；只有事实模式按 `--include-env` 语义输出空对象。
    pub include_env: bool,
    pub caps: &'static Caps,
    pub findings: Vec<Finding>,
    pub suppressed: Vec<Suppressed>,
    /// 是否真的跑到了规则引擎（有事实输入）。false = 不可分析 → 退出码 5。
    pub analyzable: bool,
}

pub fn version_line() -> String {
    format!("xfast {TOOL_VERSION} (capacity: {CAPACITY})")
}

pub fn model_checksum() -> String {
    format!("sha256:{}", sha256::hex(&sha256::digest(MODEL_STUB.as_bytes())))
}

pub fn build(target: &str, scan_digest: [u8; 32]) -> Report {
    Report {
        tool_version: TOOL_VERSION,
        corpus: CORPUS,
        run_id: format!("sha256:{}", sha256::hex(&scan_digest)),
        target: target.to_string(),
        stacks: &[],
        model_id: MODEL_ID,
        model_nodes: MODEL_NODES,
        model_checksum: model_checksum(),
        include_env: false,
        caps: &CAPS_SKELETON,
        findings: Vec::new(),
        suppressed: Vec::new(),
        analyzable: false,
    }
}

/// 事实模式：模型描述、指纹与 findings 全部来自规则引擎。
pub fn build_facts(
    target: String,
    run_digest: [u8; 32],
    findings: Vec<Finding>,
    suppressed: Vec<Suppressed>,
) -> Report {
    Report {
        tool_version: TOOL_VERSION,
        corpus: CORPUS,
        run_id: format!("sha256:{}", sha256::hex(&run_digest)),
        target,
        stacks: &STACKS_FACTS,
        model_id: rules::MODEL_ID,
        model_nodes: rules::node_count(),
        model_checksum: format!("sha256:{}", rules::tree_fingerprint()),
        include_env: true,
        caps: &CAPS_RULES,
        findings,
        suppressed,
        analyzable: true,
    }
}

impl Report {
    /// 零值严重级不输出（T-11 C-1 freeze）。
    pub fn severity_counts(&self) -> [(&'static str, usize); 4] {
        let mut counts = [("critical", 0usize), ("high", 0), ("medium", 0), ("low", 0)];
        for finding in &self.findings {
            for slot in counts.iter_mut() {
                if slot.0 == finding.severity() {
                    slot.1 += 1;
                }
            }
        }
        counts
    }

    pub fn estimated_total_gain(&self) -> &'static str {
        if self.findings.is_empty() {
            return "none";
        }
        if self.findings.iter().any(|f| f.severity() == "critical") {
            "high"
        } else if self.findings.iter().any(|f| f.severity() == "high") {
            "medium"
        } else {
            "low"
        }
    }
}

/// 输出 `run.target`：schema 要求相对路径、非空、不以 `/` 或盘符开头。
pub fn normalize_target(target: &Path) -> String {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    normalize_target_from(target, &cwd)
}

/// 事实模式的 `run.target`：源根相对被分析目录的子路径；两者相同则退回 CLI 口径。
pub fn source_target(target: &Path, source_root: &Path) -> String {
    match source_root.strip_prefix(target) {
        Ok(relative) if !relative.as_os_str().is_empty() => to_slash(relative),
        _ => normalize_target(target),
    }
}

pub fn normalize_target_from(target: &Path, cwd: &Path) -> String {
    // Windows 上带根但无盘符的路径（如 `/elsewhere/tree`）`is_absolute()` 为 false，
    // 但它并不相对 cwd；按 rooted 判定，统一走绝对路径分支。
    let target_is_rooted = target.has_root();
    let absolute_target = if target_is_rooted {
        lexical(target)
    } else {
        lexical(&cwd.join(target))
    };
    let absolute_cwd = lexical(cwd);

    let relative = if absolute_target == absolute_cwd {
        Some(".".to_string())
    } else {
        absolute_target
            .strip_prefix(&absolute_cwd)
            .ok()
            .map(to_slash)
    };

    match relative {
        Some(value) if !value.is_empty() => value,
        _ if !target_is_rooted => {
            let value = to_slash(&lexical(target));
            if value.is_empty() {
                ".".to_string()
            } else {
                value
            }
        }
        _ => absolute_target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| ".".to_string()),
    }
}

fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

fn to_slash(path: &Path) -> String {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::ParentDir => parts.push("..".to_string()),
            Component::CurDir => {}
            Component::RootDir => {}
            Component::Prefix(prefix) => parts.push(prefix.as_os_str().to_string_lossy().into_owned()),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_dot_inside_cwd_is_dot() {
        let cwd = Path::new("/work/project");
        assert_eq!(normalize_target_from(Path::new("."), cwd), ".");
        assert_eq!(normalize_target_from(Path::new("/work/project"), cwd), ".");
        assert_eq!(normalize_target_from(Path::new("./"), cwd), ".");
    }

    #[test]
    fn relative_subdir_is_preserved() {
        let cwd = Path::new("/work/project");
        assert_eq!(
            normalize_target_from(Path::new("tests/fixtures/../fixtures"), cwd),
            "tests/fixtures"
        );
    }

    #[test]
    fn absolute_inside_cwd_becomes_relative() {
        let cwd = Path::new("/work/project");
        assert_eq!(
            normalize_target_from(Path::new("/work/project/src/app"), cwd),
            "src/app"
        );
    }

    #[test]
    fn absolute_outside_cwd_uses_last_component() {
        let cwd = Path::new("/work/project");
        assert_eq!(
            normalize_target_from(Path::new("/elsewhere/tree"), cwd),
            "tree"
        );
    }

    #[test]
    fn model_checksum_is_stable_and_well_formed() {
        let value = model_checksum();
        assert!(value.starts_with("sha256:"));
        assert_eq!(value.len(), 71);
        assert_eq!(value, model_checksum());
    }
}
