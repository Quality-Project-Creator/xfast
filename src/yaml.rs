//! YAML v1 手写发射器：键序、空集合与缩进由本文件固定，保证逐字节确定。
//! `scalar` 用于报告骨架字段（CLI 基线），`yaml_str` 用于规则引擎产出的
//! findings/suppressed 文案（与规则引擎黄金样本逐字节一致）。

use crate::report::{Report, LEDGER_PATH};

pub fn render(report: &Report) -> String {
    let mut out = String::new();
    out.push_str("schema_version: 1\n");
    out.push_str("tool:\n");
    out.push_str("  name: xfast\n");
    out.push_str(&format!("  version: {}\n", scalar(report.tool_version)));
    out.push_str(&format!("  corpus: {}\n", scalar(report.corpus)));
    out.push_str("run:\n");
    out.push_str(&format!("  id: {}\n", scalar(&report.run_id)));
    out.push_str("  mode: analyze\n");
    out.push_str(&format!("  target: {}\n", scalar(&report.target)));
    out.push_str(&format!("  stacks: [{}]\n", report.stacks.join(", ")));
    out.push_str("  offline: true\n");
    out.push_str("  model:\n");
    out.push_str(&format!("    id: {}\n", scalar(report.model_id)));
    out.push_str(&format!("    nodes: {}\n", report.model_nodes));
    out.push_str(&format!("    checksum: {}\n", scalar(&report.model_checksum)));
    if report.include_env {
        out.push_str("environment: {}\n");
    }
    out.push_str("capabilities:\n");
    out.push_str(&format!("  analysis: {}\n", report.caps.analysis));
    out.push_str(&format!("  measurement: {}\n", report.caps.measurement));
    out.push_str(&format!("  degraded_reason: {}\n", report.caps.degraded_reason));

    if report.findings.is_empty() {
        out.push_str("findings: []\n");
    } else {
        out.push_str("findings:\n");
        for (n, finding) in report.findings.iter().enumerate() {
            let rule = finding.rule;
            out.push_str(&format!("  - id: F-{:03}\n", n + 1));
            out.push_str(&format!("    rule: {}\n", yaml_str(rule.id)));
            out.push_str(&format!("    severity: {}\n", finding.severity()));
            out.push_str(&format!("    impact_source: {}\n", yaml_str(&rule.impact_source())));
            out.push_str(&format!("    confidence: {}\n", confidence(finding.confidence())));
            out.push_str("    location:\n");
            out.push_str(&format!("      file: {}\n", yaml_str(&finding.file)));
            match (finding.line, finding.column) {
                (Some(line), Some(column)) => {
                    out.push_str(&format!("      line: {line}\n"));
                    out.push_str(&format!("      column: {column}\n"));
                }
                _ => {
                    out.push_str("      line: null\n");
                    out.push_str("      column: null\n");
                    out.push_str("      locatable: false\n");
                }
            }
            out.push_str("    evidence:\n");
            out.push_str(&format!("      fact: {}\n", yaml_str(rule.evidence_fact())));
            out.push_str(&format!(
                "      detail: {}\n",
                yaml_str(finding.evidence_detail())
            ));
            out.push_str(&format!("    decision_path: [{}]\n", join_ids(&finding.path)));
            out.push_str(&format!("    recommendation: {}\n", yaml_str(rule.recommendation)));
            match finding.patch() {
                Some((template, safe)) => {
                    out.push_str("    patch:\n");
                    out.push_str(&format!("      id: P-{:03}\n", n + 1));
                    out.push_str("      kind: rewrite\n");
                    out.push_str(&format!("      template: {}\n", yaml_str(template)));
                    out.push_str(&format!("      safe: {}\n", safe));
                }
                None => out.push_str("    patch: null\n"),
            }
            if finding.advisory() {
                out.push_str("    advisory: true\n");
            }
            if let Some(reason) = finding.review_reason {
                out.push_str("    review: needs_review\n");
                out.push_str(&format!("    review_reason: {}\n", yaml_str(reason)));
            }
        }
    }

    out.push_str("budgets: []\n");
    out.push_str("metrics: {}\n");
    out.push_str("verdict:\n");
    out.push_str("  keep: []\n");
    out.push_str("  revert: []\n");
    out.push_str(&format!("  ledger: {}\n", scalar(LEDGER_PATH)));
    out.push_str("summary:\n");
    out.push_str(&format!("  findings: {}\n", report.findings.len()));
    let nonzero: Vec<String> = report
        .severity_counts()
        .iter()
        .filter(|count| count.1 > 0)
        .map(|count| format!("{}: {}", count.0, count.1))
        .collect();
    if nonzero.is_empty() {
        out.push_str("  by_severity: {}\n");
    } else {
        out.push_str(&format!("  by_severity: {{ {} }}\n", nonzero.join(", ")));
    }
    out.push_str(&format!(
        "  estimated_total_gain: {}\n",
        yaml_str(report.estimated_total_gain())
    ));

    if report.suppressed.is_empty() {
        out.push_str("suppressed: []\n");
    } else {
        out.push_str("suppressed:\n");
        for entry in &report.suppressed {
            out.push_str(&format!("  - rule: {}\n", yaml_str(entry.rule.id)));
            out.push_str("    location:\n");
            out.push_str(&format!("      file: {}\n", yaml_str(&entry.file)));
            match (entry.line, entry.column) {
                (Some(line), Some(column)) => {
                    out.push_str(&format!("      line: {line}\n"));
                    out.push_str(&format!("      column: {column}\n"));
                }
                _ => {
                    out.push_str("      line: null\n");
                    out.push_str("      column: null\n");
                    out.push_str("      locatable: false\n");
                }
            }
            out.push_str(&format!("    reason: {}\n", yaml_str(entry.reason)));
            out.push_str(&format!("    overruled_by: {}\n", yaml_str(entry.overruled_by)));
        }
    }
    out
}

fn join_ids(ids: &[u32]) -> String {
    ids.iter().map(|id| id.to_string()).collect::<Vec<_>>().join(", ")
}

/// 置信度：整数值保持 `1.0` 形态，其余原样（advisory 取两位小数）。
fn confidence(value: f64) -> String {
    if (value - value.round()).abs() < f64::EPSILON {
        format!("{value:.1}")
    } else {
        format!("{value}")
    }
}

pub fn scalar(text: &str) -> String {
    if is_plain(text) {
        text.to_string()
    } else {
        let mut out = String::with_capacity(text.len() + 2);
        out.push('"');
        for ch in text.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                ch if ch.is_control() => out.push_str(&format!("\\u{:04x}", ch as u32)),
                ch => out.push(ch),
            }
        }
        out.push('"');
        out
    }
}

fn is_plain(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let reserved = ["true", "false", "null", "yes", "no", "on", "off", "~"];
    if reserved.contains(&text) {
        return false;
    }
    if text.parse::<f64>().is_ok() {
        return false;
    }
    let mut chars = text.chars();
    let first = chars.next().unwrap();
    if !(first.is_ascii_alphanumeric() || first == '.' || first == '/' || first == '_') {
        return false;
    }
    text.chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '/' | '@' | '-' | ':'))
}

/// 规则引擎侧标量口径：ASCII 白名单外一律加引号，行首 `-` 也加引号。
/// 双引号内对控制字符（含 \n \r \t、DEL、C1）与引号/反斜杠做合法 YAML 转义。
pub fn yaml_str(text: &str) -> String {
    let bare = !text.is_empty()
        && text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || "_./:#@-+".contains(ch))
        && !text.starts_with('-');
    if bare {
        text.to_string()
    } else {
        let mut out = String::with_capacity(text.len() + 2);
        out.push('"');
        for ch in text.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                ch if ch.is_control() => {
                    let code = ch as u32;
                    if code <= 0xFF {
                        out.push_str(&format!("\\x{code:02x}"));
                    } else {
                        out.push_str(&format!("\\u{code:04x}"));
                    }
                }
                ch => out.push(ch),
            }
        }
        out.push('"');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::build;

    fn rendered() -> String {
        render(&build(".", [0u8; 32]))
    }

    #[test]
    fn top_level_key_order_matches_contract() {
        let yaml = rendered();
        let order: Vec<&str> = yaml
            .lines()
            .filter(|line| !line.starts_with(' ') && line.contains(':'))
            .map(|line| line.split(':').next().unwrap())
            .collect();
        assert_eq!(
            order,
            vec![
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
            ]
        );
    }

    #[test]
    fn output_is_single_document_with_trailing_newline() {
        let yaml = rendered();
        assert!(!yaml.contains("---"));
        assert!(yaml.ends_with("suppressed: []\n"));
        assert!(!yaml.contains(" \n"));
        assert!(yaml.is_ascii());
    }

    #[test]
    fn scalars_quote_only_when_needed() {
        assert_eq!(scalar("."), ".");
        assert_eq!(scalar(".xfast/ledger.yaml"), ".xfast/ledger.yaml");
        assert_eq!(scalar("sha256:abc"), "sha256:abc");
        assert_eq!(scalar(""), "\"\"");
        assert_eq!(scalar("true"), "\"true\"");
        assert_eq!(scalar("a b"), "\"a b\"");
        assert_eq!(scalar("a\"b"), "\"a\\\"b\"");
        assert_eq!(scalar("1.5"), "\"1.5\"");
    }

    #[test]
    fn yaml_str_escapes_control_chars_and_quotes() {
        assert_eq!(yaml_str("react.async.parallel"), "react.async.parallel");
        assert_eq!(yaml_str("app/page.tsx"), "app/page.tsx");
        assert_eq!(yaml_str("weird\u{1}.tsx"), "\"weird\\x01.tsx\"");
        assert_eq!(yaml_str("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(yaml_str("line\nbreak\ttab"), "\"line\\nbreak\\ttab\"");
        assert_eq!(yaml_str("del\u{7f}c1\u{85}"), "\"del\\x7fc1\\x85\"");
        assert!(!yaml_str("weird\u{1}.tsx").chars().any(|ch| ch.is_control()));
    }
}
