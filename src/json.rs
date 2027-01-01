//! 最小 JSON 支持：契约文件解析（只读）与 `--format json` 输出。
//!
//! 安全上限（审计 P2）：输入 ≤ 1 MiB、嵌套深度 ≤ 64、重复键一律拒绝。
//! 超限返回 `ParseError::Limit`（契约闸按 §4.6 退出码 5 处理），语法/重复键返回 `Syntax`（退出码 64）。

use crate::report::{Report, LEDGER_PATH};

pub const MAX_INPUT_BYTES: usize = 1 << 20;
pub const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Syntax(String),
    Limit(String),
}

impl ParseError {
    #[cfg(test)]
    pub fn is_limit(&self) -> bool {
        matches!(self, ParseError::Limit(_))
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Syntax(message) | ParseError::Limit(message) => f.write_str(message),
        }
    }
}

fn syntax(message: impl Into<String>) -> ParseError {
    ParseError::Syntax(message.into())
}

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(entries) => Some(entries),
            _ => None,
        }
    }
}

pub fn parse(text: &str) -> Result<Json, ParseError> {
    if text.len() > MAX_INPUT_BYTES {
        return Err(ParseError::Limit(format!(
            "JSON input is {} bytes, above the {MAX_INPUT_BYTES} byte limit",
            text.len()
        )));
    }
    let mut parser = Parser { bytes: text.as_bytes(), pos: 0, depth: 0 };
    let value = parser.value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(syntax(format!("trailing characters at byte {}", parser.pos)));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while let Some(byte) = self.bytes.get(self.pos) {
            if matches!(byte, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn expect(&mut self, byte: u8) -> Result<(), ParseError> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(syntax(format!(
                "expected '{}' at byte {}",
                byte as char, self.pos
            )))
        }
    }

    fn value(&mut self) -> Result<Json, ParseError> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(byte) if byte == b'-' || byte.is_ascii_digit() => self.number(),
            Some(byte) => Err(syntax(format!(
                "unexpected character '{}' at byte {}",
                byte as char, self.pos
            ))),
            None => Err(syntax("unexpected end of input")),
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Result<Json, ParseError> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(syntax(format!("invalid literal at byte {}", self.pos)))
        }
    }

    fn enter(&mut self) -> Result<(), ParseError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(ParseError::Limit(format!(
                "JSON nesting depth exceeds the limit of {MAX_DEPTH}"
            )));
        }
        Ok(())
    }

    fn object(&mut self) -> Result<Json, ParseError> {
        self.enter()?;
        let result = self.object_body();
        self.depth -= 1;
        result
    }

    fn object_body(&mut self) -> Result<Json, ParseError> {
        self.expect(b'{')?;
        let mut entries: Vec<(String, Json)> = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(entries));
        }
        loop {
            self.skip_ws();
            let key_pos = self.pos;
            let key = self.string()?;
            // 重复键一律拒绝（fail-closed），避免 first/last 语义歧义。
            if entries.iter().any(|(existing, _)| existing == &key) {
                return Err(syntax(format!(
                    "duplicate key '{}' at byte {}",
                    key.escape_debug(),
                    key_pos
                )));
            }
            self.skip_ws();
            self.expect(b':')?;
            let value = self.value()?;
            entries.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(entries));
                }
                _ => return Err(syntax(format!("expected ',' or '}}' at byte {}", self.pos))),
            }
        }
    }

    fn array(&mut self) -> Result<Json, ParseError> {
        self.enter()?;
        let result = self.array_body();
        self.depth -= 1;
        result
    }

    fn array_body(&mut self) -> Result<Json, ParseError> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err(syntax(format!("expected ',' or ']' at byte {}", self.pos))),
            }
        }
    }

    fn string(&mut self) -> Result<String, ParseError> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let byte = self
                .peek()
                .ok_or_else(|| syntax("unterminated string"))?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let escape = self
                        .peek()
                        .ok_or_else(|| syntax("unterminated escape"))?;
                    self.pos += 1;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.hex4()?;
                            if (0xD800..0xDC00).contains(&code) {
                                if self.peek() == Some(b'\\') {
                                    self.pos += 1;
                                    self.expect(b'u')?;
                                    let low = self.hex4()?;
                                    if (0xDC00..0xE000).contains(&low) {
                                        let combined = 0x10000
                                            + ((code as u32 - 0xD800) << 10)
                                            + (low as u32 - 0xDC00);
                                        out.push(char::from_u32(combined).unwrap_or('\u{fffd}'));
                                    } else {
                                        out.push('\u{fffd}');
                                    }
                                } else {
                                    out.push('\u{fffd}');
                                }
                            } else {
                                out.push(char::from_u32(code as u32).unwrap_or('\u{fffd}'));
                            }
                        }
                        other => {
                            return Err(syntax(format!(
                                "invalid escape '\\{}' at byte {}",
                                other as char, self.pos
                            )))
                        }
                    }
                }
                byte if byte < 0x20 => {
                    return Err(syntax(format!("control character at byte {}", self.pos - 1)))
                }
                byte if byte < 0x80 => out.push(byte as char),
                _ => {
                    // 非 ASCII：按 UTF-8 多字节解码。
                    let start = self.pos - 1;
                    let len =
                        utf8_len(byte).ok_or_else(|| syntax(format!("bad UTF-8 at byte {start}")))?;
                    let end = start + len;
                    if end > self.bytes.len() {
                        return Err(syntax(format!("truncated UTF-8 at byte {start}")));
                    }
                    let piece = std::str::from_utf8(&self.bytes[start..end])
                        .map_err(|_| syntax(format!("bad UTF-8 at byte {start}")))?;
                    out.push_str(piece);
                    self.pos = end;
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u16, ParseError> {
        if self.pos + 4 > self.bytes.len() {
            return Err(syntax("truncated \\u escape"));
        }
        let mut value = 0u16;
        for _ in 0..4 {
            let byte = self.bytes[self.pos];
            self.pos += 1;
            let digit = (byte as char)
                .to_digit(16)
                .ok_or_else(|| syntax(format!("invalid hex digit at byte {}", self.pos - 1)))?;
            value = value * 16 + digit as u16;
        }
        Ok(value)
    }

    fn number(&mut self) -> Result<Json, ParseError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(b) if b.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(b) if b.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(b) if b.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let token = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| syntax("invalid number"))?;
        token
            .parse::<f64>()
            .map(Json::Num)
            .map_err(|_| syntax(format!("invalid number at byte {start}")))
    }
}

fn utf8_len(first: u8) -> Option<usize> {
    match first {
        0x00..=0x7f => Some(1),
        0xc0..=0xdf => Some(2),
        0xe0..=0xef => Some(3),
        0xf0..=0xf7 => Some(4),
        _ => None,
    }
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

pub fn render(report: &Report) -> String {
    let mut out = String::new();
    out.push_str("{\"schema_version\":1,");
    out.push_str("\"tool\":{\"name\":\"xfast\",\"version\":");
    out.push_str(&escape(report.tool_version));
    out.push_str(",\"corpus\":");
    out.push_str(&escape(report.corpus));
    out.push_str("},");
    out.push_str("\"run\":{\"id\":");
    out.push_str(&escape(&report.run_id));
    out.push_str(",\"mode\":\"analyze\",\"target\":");
    out.push_str(&escape(&report.target));
    out.push_str(",\"stacks\":[");
    for (index, stack) in report.stacks.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&escape(stack));
    }
    out.push_str("],\"offline\":true,\"model\":{\"id\":");
    out.push_str(&escape(report.model_id));
    out.push_str(",\"nodes\":");
    out.push_str(&report.model_nodes.to_string());
    out.push_str(",\"checksum\":");
    out.push_str(&escape(&report.model_checksum));
    out.push_str("}},");
    if report.include_env {
        out.push_str("\"environment\":{},");
    }
    out.push_str("\"capabilities\":{\"analysis\":");
    out.push_str(&escape(report.caps.analysis));
    out.push_str(",\"measurement\":");
    out.push_str(&escape(report.caps.measurement));
    out.push_str(",\"degraded_reason\":");
    out.push_str(&escape(report.caps.degraded_reason));
    out.push_str("},");

    out.push_str("\"findings\":[");
    for (index, finding) in report.findings.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let rule = finding.rule;
        out.push_str("{\"id\":");
        out.push_str(&escape(&format!("F-{:03}", index + 1)));
        out.push_str(",\"rule\":");
        out.push_str(&escape(rule.id));
        out.push_str(",\"severity\":");
        out.push_str(&escape(finding.severity()));
        out.push_str(",\"impact_source\":");
        out.push_str(&escape(&rule.impact_source()));
        out.push_str(",\"confidence\":");
        out.push_str(&format!("{}", finding.confidence()));
        out.push_str(",\"location\":{\"file\":");
        out.push_str(&escape(&finding.file));
        match (finding.line, finding.column) {
            (Some(line), Some(column)) => {
                out.push_str(",\"line\":");
                out.push_str(&line.to_string());
                out.push_str(",\"column\":");
                out.push_str(&column.to_string());
            }
            _ => {
                out.push_str(",\"line\":null,\"column\":null,\"locatable\":false");
            }
        }
        out.push_str("},\"evidence\":{\"fact\":");
        out.push_str(&escape(rule.evidence_fact()));
        out.push_str(",\"detail\":");
        out.push_str(&escape(finding.evidence_detail()));
        out.push_str("},\"decision_path\":[");
        let path: Vec<String> = finding.path.iter().map(|id| id.to_string()).collect();
        out.push_str(&path.join(","));
        out.push_str("],\"recommendation\":");
        out.push_str(&escape(rule.recommendation));
        out.push_str(",\"patch\":");
        match finding.patch() {
            Some((template, safe)) => {
                out.push_str(&format!(
                    "{{\"id\":\"P-{:03}\",\"kind\":\"rewrite\",\"template\":{},\"safe\":{}}}",
                    index + 1,
                    escape(template),
                    safe
                ));
            }
            None => out.push_str("null"),
        }
        // advisory 只在 true 时输出（与 YAML 黄金一致；省略即默认 false，C-1 可选键）。
        if finding.advisory() {
            out.push_str(",\"advisory\":true");
        }
        if let Some(reason) = finding.review_reason {
            out.push_str(",\"review\":\"needs_review\",\"review_reason\":");
            out.push_str(&escape(reason));
        }
        out.push('}');
    }
    out.push_str("],");
    out.push_str("\"budgets\":[],");
    out.push_str("\"metrics\":{},");
    out.push_str("\"verdict\":{\"keep\":[],\"revert\":[],\"ledger\":");
    out.push_str(&escape(LEDGER_PATH));
    out.push_str("},");
    out.push_str("\"summary\":{\"findings\":");
    out.push_str(&report.findings.len().to_string());
    out.push_str(",\"by_severity\":{");
    let counts: Vec<String> = report
        .severity_counts()
        .iter()
        .filter(|count| count.1 > 0)
        .map(|count| format!("\"{}\":{}", count.0, count.1))
        .collect();
    out.push_str(&counts.join(","));
    out.push_str("},\"estimated_total_gain\":");
    out.push_str(&escape(report.estimated_total_gain()));
    out.push_str("},");

    out.push_str("\"suppressed\":[");
    for (index, entry) in report.suppressed.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"rule\":");
        out.push_str(&escape(entry.rule.id));
        out.push_str(",\"location\":{\"file\":");
        out.push_str(&escape(&entry.file));
        match (entry.line, entry.column) {
            (Some(line), Some(column)) => {
                out.push_str(",\"line\":");
                out.push_str(&line.to_string());
                out.push_str(",\"column\":");
                out.push_str(&column.to_string());
            }
            _ => {
                out.push_str(",\"line\":null,\"column\":null,\"locatable\":false");
            }
        }
        out.push_str("},\"reason\":");
        out.push_str(&escape(entry.reason));
        out.push_str(",\"overruled_by\":");
        out.push_str(&escape(entry.overruled_by));
        out.push('}');
    }
    out.push_str("]}");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
        value
            .as_object()
            .unwrap()
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
            .unwrap()
    }

    #[test]
    fn parses_nested_contract_shape() {
        let value = parse(r#"{"a": [1, true, null, "x\u0041"], "b": {"c": -2.5}}"#).unwrap();
        let a = field(&value, "a").as_array().unwrap();
        assert_eq!(a[0], Json::Num(1.0));
        assert_eq!(a[1], Json::Bool(true));
        assert_eq!(a[2], Json::Null);
        assert_eq!(a[3], Json::Str("xA".to_string()));
        assert_eq!(field(field(&value, "b"), "c"), &Json::Num(-2.5));
    }

    #[test]
    fn rejects_trailing_garbage() {
        assert!(parse("{} x").is_err());
        assert!(parse("{").is_err());
        assert!(parse("{\"a\":}").is_err());
    }

    #[test]
    fn escapes_json_strings() {
        assert_eq!(escape("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
    }

    #[test]
    fn rejects_deep_nesting_with_limit_error() {
        let deep = format!("{}{}", "[".repeat(200_000), "]".repeat(200_000));
        let error = parse(&deep).unwrap_err();
        assert!(error.is_limit(), "{error}");
        assert!(error.to_string().contains("depth"), "{error}");
        // 恰好在上限内的嵌套仍可解析。
        let ok = format!("{}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        assert!(parse(&ok).is_ok());
        let over = format!("{}{}", "[".repeat(MAX_DEPTH + 1), "]".repeat(MAX_DEPTH + 1));
        assert!(parse(&over).unwrap_err().is_limit());
    }

    #[test]
    fn rejects_oversized_input_with_limit_error() {
        let big = format!("{{{} }}", " ".repeat(MAX_INPUT_BYTES));
        let error = parse(&big).unwrap_err();
        assert!(error.is_limit(), "{error}");
        assert!(error.to_string().contains("limit"), "{error}");
    }

    #[test]
    fn rejects_duplicate_object_keys() {
        let error = parse(r#"{"a":1,"a":2}"#).unwrap_err();
        assert!(!error.is_limit());
        assert!(error.to_string().contains("duplicate key 'a'"), "{error}");
        assert!(parse(r#"{"outer":{"b":1,"b":2}}"#).is_err());
        assert!(parse(r#"{"a":1,"b":2}"#).is_ok());
    }
}
