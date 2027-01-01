//! 事实向量加载（facts.tsv）。行格式 `file<TAB>fact_key<TAB>value`，`*` 表示 repo 作用域。
//! 缺失事实**不**等于 false：按 facts-v0 §2 的缺省列落值。

use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Val {
    B(bool),
    I(i64),
    S(&'static str),
}

pub const REPO_SCOPE: &str = "*";

pub struct Store {
    m: BTreeMap<(String, String), Val>,
    spans: BTreeMap<(String, String), (u32, u32)>,
}

impl Store {
    pub fn parse(text: &str) -> Store {
        let mut m = BTreeMap::new();
        let mut spans = BTreeMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut it = line.split('\t');
            let (f, k, v) = match (it.next(), it.next(), it.next()) {
                (Some(f), Some(k), Some(v)) => (f.trim(), k.trim(), v.trim()),
                _ => continue,
            };
            let val = match v {
                "true" => Val::B(true),
                "false" => Val::B(false),
                _ => match v.parse::<i64>() {
                    Ok(n) => Val::I(n),
                    Err(_) => intern(v),
                },
            };
            let key = (f.to_string(), k.to_string());
            if let (Some(line), Some(column)) = (it.next(), it.next()) {
                if let (Ok(line), Ok(column)) =
                    (line.trim().parse::<u32>(), column.trim().parse::<u32>())
                {
                    if line >= 1 && column >= 1 {
                        spans.insert(key.clone(), (line, column));
                    }
                }
            }
            m.insert(key, val);
        }
        Store { m, spans }
    }

    pub fn get(&self, file: &str, key: &str) -> Val {
        if let Some(v) = self.m.get(&(file.to_string(), key.to_string())) {
            return *v;
        }
        if let Some(v) = self.m.get(&(REPO_SCOPE.to_string(), key.to_string())) {
            return *v;
        }
        default_of(key)
    }

    /// 可选事实 span（facts.tsv 第 4/5 列：1 基 line/column）；缺失返回 None。
    pub fn span(&self, file: &str, key: &str) -> Option<(u32, u32)> {
        self.spans
            .get(&(file.to_string(), key.to_string()))
            .copied()
    }

    /// 事实里出现过的文件（不含 `*` 作用域），BTreeSet 顺序 = 字节序，保证确定性。
    pub fn files(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (file, _) in self.m.keys() {
            if file == REPO_SCOPE {
                continue;
            }
            if out.last().map(|last| last != file).unwrap_or(true) {
                out.push(file.clone());
            }
        }
        out
    }
}

/// facts-v0 §2 缺省列。缺失事实落在这里，不用「缺失」代替 false。
fn default_of(key: &str) -> Val {
    match key {
        "js.await.has_dependency" => Val::B(true),
        "react.hook.body_calls_function" => Val::B(true),
        "repo.build.framework" => Val::S("unknown"),
        "react.component.render_cost" => Val::S("low"),
        "js.await.flag_guard_order" => Val::S("none"),
        k if k.contains("_count") || k.ends_with("_length") => Val::I(0),
        _ => Val::B(false),
    }
}

/// 枚举值是闭集；不认识的取值收敛到 `unknown`（facts-v0 §3 兜底约定）。
fn intern(s: &str) -> Val {
    Val::S(match s {
        "next" => "next",
        "vite" => "vite",
        "cra" => "cra",
        "remix" => "remix",
        "high" => "high",
        "medium" => "medium",
        "low" => "low",
        "small" => "small",
        "large" => "large",
        "await_first" => "await_first",
        "guard_first" => "guard_first",
        "none" => "none",
        _ => "unknown",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rows_and_scopes() {
        let store = Store::parse(
            "# c\n*	repo.build.framework	next\na.ts	js.async.await_count	3\na.ts	js.await.in_loop	true\n",
        );
        assert_eq!(store.get("a.ts", "repo.build.framework"), Val::S("next"));
        assert_eq!(store.get("a.ts", "js.async.await_count"), Val::I(3));
        assert_eq!(store.get("a.ts", "js.await.in_loop"), Val::B(true));
        assert_eq!(store.files(), vec!["a.ts".to_string()]);
    }

    #[test]
    fn missing_facts_land_on_frozen_defaults() {
        let store = Store::parse("");
        assert_eq!(store.get("a.ts", "js.await.has_dependency"), Val::B(true));
        assert_eq!(store.get("a.ts", "react.hook.body_calls_function"), Val::B(true));
        assert_eq!(store.get("a.ts", "repo.build.framework"), Val::S("unknown"));
        assert_eq!(store.get("a.ts", "react.component.render_cost"), Val::S("low"));
        assert_eq!(store.get("a.ts", "js.await.flag_guard_order"), Val::S("none"));
        assert_eq!(store.get("a.ts", "js.async.await_count"), Val::I(0));
        assert_eq!(store.get("a.ts", "js.await.waterfall_chain_length"), Val::I(0));
        assert_eq!(store.get("a.ts", "react.hook.usememo"), Val::B(false));
    }

    #[test]
    fn unknown_enum_value_falls_back() {
        assert_eq!(intern("svelte"), Val::S("unknown"));
        assert_eq!(intern("next"), Val::S("next"));
    }

    #[test]
    fn parses_optional_line_column_spans() {
        let store = Store::parse(
            "a.ts\tjs.await.sequence_independent\ttrue\t12\t5\nb.ts\tjs.async.await_count\t3\t0\t0\n",
        );
        assert_eq!(store.span("a.ts", "js.await.sequence_independent"), Some((12, 5)));
        assert_eq!(store.span("b.ts", "js.async.await_count"), None);
        assert_eq!(store.span("a.ts", "missing"), None);
    }
}
