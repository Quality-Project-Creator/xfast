//! 最小 TSX/TS 事实抽取器（**heuristic / partial**）。
//!
//! 只用文本与括号平衡做结构化推断，没有 AST，也没有类型信息：
//! 覆盖 facts-v0 45 条里与「结构可判定」相关的 26 条，其余按 facts-v0 §2
//! 缺省列落值。因此 `--extract` 的结论必须视为**近似**，不能替代
//! `--facts` 的事实向量；实测覆盖与偏离见 REPORT.md §4。

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::scan::IGNORED_DIRS;

const SOURCE_EXT: [&str; 6] = ["ts", "tsx", "js", "jsx", "mjs", "cjs"];
const HEAVY_PREFIX: [&str; 3] = ["@monaco-editor/", "@react-three/", "@tiptap/"];
const HEAVY_EXACT: [&str; 7] = [
    "monaco-editor",
    "echarts",
    "chart.js",
    "three",
    "pdfjs-dist",
    "mapbox-gl",
    "leaflet",
];
const NONCRITICAL_PREFIX: [&str; 6] = [
    "@vercel/analytics",
    "@vercel/speed-insights",
    "@sentry/",
    "react-ga",
    "mixpanel",
    "amplitude",
];
const NONCRITICAL_EXACT: [&str; 4] = ["gtag", "posthog-js", "logrocket", "datadog-"];
const BARREL_PACKAGES: [&str; 8] = [
    "lucide-react",
    "@mui/material",
    "@mui/icons-material",
    "@tabler/icons-react",
    "react-icons",
    "@headlessui/react",
    "lodash",
    "date-fns",
];
/// Next.js 15 `experimental.optimizePackageImports` 默认列表（源码
/// `next/dist/server/config.js`，含 `modularizeImports` 默认的 `lodash`）。
/// 这些包在 Next 15 中已按成员改写导入，不应再报 barrel_imports。
const NEXT_DEFAULT_OPTIMIZED: [&str; 75] = [
    "lucide-react",
    "date-fns",
    "lodash-es",
    "ramda",
    "antd",
    "react-bootstrap",
    "ahooks",
    "@ant-design/icons",
    "@headlessui/react",
    "@headlessui-float/react",
    "@heroicons/react/20/solid",
    "@heroicons/react/24/solid",
    "@heroicons/react/24/outline",
    "@visx/visx",
    "@tremor/react",
    "rxjs",
    "@mui/material",
    "@mui/icons-material",
    "recharts",
    "react-use",
    "effect",
    "@effect/schema",
    "@effect/platform",
    "@effect/platform-node",
    "@effect/platform-browser",
    "@effect/platform-bun",
    "@effect/sql",
    "@effect/sql-mssql",
    "@effect/sql-mysql2",
    "@effect/sql-pg",
    "@effect/sql-sqlite-node",
    "@effect/sql-sqlite-bun",
    "@effect/sql-sqlite-wasm",
    "@effect/sql-sqlite-react-native",
    "@effect/rpc",
    "@effect/rpc-http",
    "@effect/typeclass",
    "@effect/experimental",
    "@effect/opentelemetry",
    "@material-ui/core",
    "@material-ui/icons",
    "@tabler/icons-react",
    "mui-core",
    "react-icons/ai",
    "react-icons/bi",
    "react-icons/bs",
    "react-icons/cg",
    "react-icons/ci",
    "react-icons/di",
    "react-icons/fa",
    "react-icons/fa6",
    "react-icons/fc",
    "react-icons/fi",
    "react-icons/gi",
    "react-icons/go",
    "react-icons/gr",
    "react-icons/hi",
    "react-icons/hi2",
    "react-icons/im",
    "react-icons/io",
    "react-icons/io5",
    "react-icons/lia",
    "react-icons/lib",
    "react-icons/lu",
    "react-icons/md",
    "react-icons/pi",
    "react-icons/ri",
    "react-icons/rx",
    "react-icons/si",
    "react-icons/sl",
    "react-icons/tb",
    "react-icons/tfi",
    "react-icons/ti",
    "react-icons/vsc",
    "react-icons/wi",
];
const BARREL_REVIEW_REASON: &str =
    "barrel package may be optimized by framework defaults; verify before acting";
const BARREL_VERSION_REVIEW_REASON: &str =
    "next version unknown or <13.5; default optimizePackageImports not assumed";
/// `optimizePackageImports` 默认包列表自 Next.js 13.5.0 引入（对 v13.4.19 与
/// v13.5.0 的 `packages/next/src/server/config.ts` 核对；13.4 及更早无默认列表）。
const NEXT_OPTIMIZE_DEFAULTS_SINCE: (u32, u32, u32) = (13, 5, 0);
const ROUTE_METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

/// 抽取阶段的降级候选：规则无法证明成立、也不应给安全建议，显式降级为 needs_review。
#[derive(Clone)]
pub struct Review {
    pub rule_id: &'static str,
    pub file: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub reason: &'static str,
}

pub struct Extracted {
    pub facts: String,
    pub files: usize,
    pub keys: usize,
    pub reviews: Vec<Review>,
}

pub fn extract(root: &Path) -> Extracted {
    let mut rows: Vec<(String, &'static str, String, Option<(u32, u32)>)> = Vec::new();
    let repo_rows = repo_facts(root);
    let framework = repo_rows
        .iter()
        .find(|(key, _)| *key == "repo.build.framework")
        .map(|(_, value)| value.as_str())
        .unwrap_or("unknown")
        .to_string();
    let optimize_packages = repo_rows
        .iter()
        .find(|(key, _)| *key == "repo.build.optimize_package_imports")
        .map(|(_, value)| value == "true")
        .unwrap_or(false);
    let manifest = fs::read_to_string(root.join("package.json")).unwrap_or_default();
    let next_version = parse_next_version(&manifest);
    let next_optimize_defaults = framework == "next" && next_version_has_defaults(next_version);
    for (key, value) in repo_rows {
        rows.push(("*".to_string(), key, value, None));
    }

    let mut sources: Vec<(String, PathBuf)> = Vec::new();
    walk(root, root, &mut sources);
    sources.sort_by(|a, b| a.0.cmp(&b.0));

    let mut keys = 0usize;
    let mut reviews = Vec::new();
    for (relative, path) in &sources {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(_) => continue,
        };
        let (facts, file_reviews) = file_facts(
            root,
            relative,
            &text,
            &framework,
            optimize_packages,
            next_optimize_defaults,
        );
        keys += facts.len();
        reviews.extend(file_reviews);
        for (key, value, span) in facts {
            rows.push((relative.clone(), key, value, span));
        }
    }

    let mut facts = String::from("# extracted by xfast --extract (heuristic/partial; not a fact vector)\n");
    for (file, key, value, span) in &rows {
        facts.push_str(file);
        facts.push('\t');
        facts.push_str(key);
        facts.push('\t');
        facts.push_str(value);
        if let Some((line, column)) = span {
            let _ = write!(facts, "\t{line}\t{column}");
        }
        facts.push('\n');
    }
    Extracted { facts, files: sources.len(), keys, reviews }
}

// ---------------------------------------------------------------- repo scope

fn repo_facts(root: &Path) -> Vec<(&'static str, String)> {
    let manifest = fs::read_to_string(root.join("package.json")).unwrap_or_default();
    let config = fs::read_to_string(root.join("next.config.js"))
        .or_else(|_| fs::read_to_string(root.join("next.config.mjs")))
        .or_else(|_| fs::read_to_string(root.join("next.config.ts")))
        .unwrap_or_default();

    let framework = if manifest.contains("\"next\"") || !config.is_empty() {
        "next"
    } else if manifest.contains("\"@remix-run/") {
        "remix"
    } else if manifest.contains("\"vite\"") {
        "vite"
    } else if manifest.contains("\"react-scripts\"") {
        "cra"
    } else {
        "unknown"
    };
    let optimize = config.contains("optimizePackageImports");
    let compiler = manifest.contains("babel-plugin-react-compiler")
        || manifest.contains("react-compiler-runtime")
        || config.contains("reactCompiler");

    vec![
        ("repo.build.framework", framework.to_string()),
        ("repo.build.optimize_package_imports", optimize.to_string()),
        ("repo.react.compiler_enabled", compiler.to_string()),
    ]
}

// ---------------------------------------------------------------- per file

type Fact = (&'static str, String, Option<(u32, u32)>);

fn file_facts(
    root: &Path,
    file: &str,
    text: &str,
    framework: &str,
    optimize_packages: bool,
    next_optimize_defaults: bool,
) -> (Vec<Fact>, Vec<Review>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<Fact> = Vec::new();
    let mut push = |key: &'static str, value: String, span: Option<(u32, u32)>| {
        out.push((key, value, span));
    };

    let awaits = await_bindings(&lines);
    let await_count = count_awaits(&lines);
    let in_loop_span = await_in_loop_span(&lines);
    let in_loop = in_loop_span.is_some();
    let independent = await_independence(&lines, file, !in_loop, text.contains("try {"));

    let first_await = first_await_span(&lines);
    push("js.async.await_count", await_count.to_string(), first_await);
    push("js.await.in_loop", in_loop.to_string(), in_loop_span);
    push(
        "js.await.has_dependency",
        independent.has_dependency.to_string(),
        independent.dependency_span.or(first_await),
    );
    push(
        "js.await.sequence_independent",
        independent.sequence_independent.to_string(),
        if independent.sequence_independent { independent.spans.first().copied() } else { None },
    );
    let try_span = first_substr_span(&lines, "try {");
    push(
        "js.await.same_try_block",
        (await_count >= 2 && text.contains("try {")).to_string(),
        try_span,
    );

    let independent_prefix = awaits.iter().enumerate().any(|(index, (line, _))| {
        let earlier: Vec<&String> = awaits[..index].iter().flat_map(|(_, names)| names.iter()).collect();
        !earlier.iter().any(|name| references(lines[*line], name))
    });
    let mut parallelizable_prefix = await_count >= 3 && independent_prefix && !in_loop;
    let mut waterfall_chain_length = await_count;

    if let Some((index, args)) = promise_all(&lines) {
        let pa_span = line_substr_span(&lines, index, "Promise.all(");
        push("js.await.promise_all_arg_count", args.to_string(), pa_span);
        let destructured = destructured_names(&lines[index]);
        let tails: Vec<usize> = awaits
            .iter()
            .filter(|(line, _)| *line > index)
            .map(|(line, _)| *line)
            .filter(|line| !destructured.iter().any(|name| references(lines[*line], name)))
            .collect();
        push("js.await.independent_tail_count", tails.len().to_string(), pa_span);
        push(
            "js.await.promise_all_then_independent",
            (!tails.is_empty()).to_string(),
            pa_span,
        );
    }
    let better_all = text.contains("better-all") || prestarted_promise(&lines, &awaits);
    let better_span = first_substr_span(&lines, "better-all").or_else(|| {
        let first_await = awaits.first().map(|(line, _)| *line).unwrap_or(usize::MAX);
        lines.iter().take(first_await).enumerate().find_map(|(index, line)| {
            let trimmed = line.trim_start();
            (trimmed.starts_with("const ") && trimmed.contains('=') && !trimmed.contains("await"))
                .then(|| line_span(&lines, index))
        })
    });
    push("js.await.uses_better_all", better_all.to_string(), better_span);

    let (order, cheap, independent_operand) = flag_guard(&lines, &awaits);
    push("js.await.flag_guard_order", order.to_string(), first_await);
    push("js.await.flag_guard_cheap_operand", cheap.to_string(), first_await);
    push(
        "js.await.flag_guard_operand_independent",
        independent_operand.to_string(),
        first_await,
    );

    let (branch_uses, guard_before_use) = defer_candidate(&lines);
    let defer_span = awaits.first().and_then(|(line, _)| {
        lines.get(*line).and_then(|l| l.find("await").map(|pos| {
            ((*line + 1) as u32, (l[..pos].chars().count() + 1) as u32)
        }))
    });
    push("js.await.binding_branch_use_count", branch_uses.to_string(), defer_span);
    push("js.await.guard_before_use", guard_before_use.to_string(), defer_span);

    let route_span;
    let route;
    if is_route_file(file) {
        let analysis = analyze_route_file(&lines);
        route = analysis.handler_found;
        route_span = analysis.span;
        // 路由文件按「单个处理函数」隔离评估，不再把 GET/POST/PATCH 的 await 合并；
        // 只有函数内数据依赖闭包能证明某个 await 与全部前序 await 无关时才置 true。
        parallelizable_prefix = analysis.parallelizable_prefix && !in_loop;
        waterfall_chain_length = analysis.waterfall;
    } else {
        route = text.contains("'use server'");
        route_span = first_substr_span(&lines, "'use server'");
    }
    push("react.route.handler", route.to_string(), route_span);
    push(
        "js.await.parallelizable_prefix",
        parallelizable_prefix.to_string(),
        route_span.or(first_await),
    );
    push(
        "js.await.waterfall_chain_length",
        waterfall_chain_length.to_string(),
        route_span.or(first_await),
    );
    push(
        "react.file.is_root_layout",
        is_root_layout(file).to_string(),
        lines.first().map(|_| (1, 1)),
    );
    let (async_component_flag, awaits_before_jsx_flag, async_span) = async_component(&lines);
    let async_server = async_component_flag && !text.contains("'use client'");
    push("react.component.async_server", async_server.to_string(), async_span);
    push(
        "react.component.awaits_before_jsx",
        awaits_before_jsx_flag.to_string(),
        async_span.or(first_await),
    );
    let suspense_span = first_substr_span(&lines, "<Suspense");
    let route_loading_boundary = has_route_loading_boundary(root, file);
    push(
        "react.jsx.suspense_boundary_in_file",
        (text.contains("<Suspense") || route_loading_boundary).to_string(),
        suspense_span,
    );

    let import_entries = import_entries(&lines);
    let mut actionable_barrel: Option<(&ImportEntry, i64)> = None;
    let mut review_barrel: Option<&ImportEntry> = None;
    let mut review_barrel_reason = if framework == "next" && !next_optimize_defaults {
        BARREL_VERSION_REVIEW_REASON
    } else {
        BARREL_REVIEW_REASON
    };
    for entry in &import_entries {
        if entry.type_only || entry.named_runtime < 1 || !is_barrel(root, file, &entry.source) {
            continue;
        }
        if entry.source.starts_with('.') {
            match &mut actionable_barrel {
                Some((_, total)) => *total += entry.named_runtime,
                slot => *slot = Some((entry, entry.named_runtime)),
            }
            continue;
        }
        let known_default =
            framework == "next" && next_optimize_defaults && is_next_default_optimized(&entry.source);
        if known_default {
            continue;
        }
        let may_be_frame_default = framework == "next" || framework == "unknown";
        if may_be_frame_default {
            if review_barrel.is_none() {
                review_barrel = Some(entry);
                review_barrel_reason = if framework == "next" && !next_optimize_defaults {
                    BARREL_VERSION_REVIEW_REASON
                } else {
                    BARREL_REVIEW_REASON
                };
            }
        } else {
            match &mut actionable_barrel {
                Some((_, total)) => *total += entry.named_runtime,
                slot => *slot = Some((entry, entry.named_runtime)),
            }
        }
    }
    if let Some((entry, named)) = actionable_barrel {
        push("js.import.barrel_package", "true".to_string(), Some(entry.span));
        push(
            "react.import.named_from_barrel_count",
            named.to_string(),
            Some(entry.span),
        );
    }
    let heavy_entry = import_entries.iter().find(|entry| is_heavy(&entry.source));
    push(
        "react.import.heavy_static",
        heavy_entry.is_some().to_string(),
        heavy_entry.map(|entry| entry.span),
    );
    let noncritical_entry = import_entries
        .iter()
        .find(|entry| is_noncritical(&entry.source));
    push(
        "react.import.third_party_noncritical",
        noncritical_entry.is_some().to_string(),
        noncritical_entry.map(|entry| entry.span),
    );
    let dynamic_span = first_any_substr_span(&lines, &["dynamic(", "lazy(", "import("]);
    push(
        "react.import.dynamic_wrapped",
        dynamic_span.is_some().to_string(),
        dynamic_span,
    );
    let dynamic_nonliteral_flag = dynamic_nonliteral(text);
    let nonliteral_span = if dynamic_nonliteral_flag {
        dynamic_nonliteral_span(&lines).or_else(|| first_substr_span(&lines, "import("))
    } else {
        None
    };
    push(
        "react.import.dynamic_nonliteral",
        dynamic_nonliteral_flag.to_string(),
        nonliteral_span,
    );
    let literal_map_flag = literal_loader_map(&lines);
    let literal_map_span = if literal_map_flag { literal_loader_span(&lines) } else { None };
    push(
        "react.import.dynamic_literal_map",
        literal_map_flag.to_string(),
        literal_map_span,
    );
    let path_flag = variable_path_segment(text);
    let path_span = if path_flag { variable_path_span(&lines) } else { None };
    push(
        "react.fs.path_variable_segment",
        path_flag.to_string(),
        path_span,
    );

    let memoized_span = first_any_substr_span(&lines, &["= memo(", "memo(function", "React.memo("]);
    push(
        "react.component.memoized",
        memoized_span.is_some().to_string(),
        memoized_span,
    );
    let memo_span = first_substr_span(&lines, "useMemo(");
    match memo_body(text) {
        Some(memo) => {
            let operators = operator_count(&memo.body);
            let calls = memo.body.contains('(') || memo.body.contains("new ");
            push("react.hook.usememo", "true".to_string(), memo_span);
            push("react.hook.body_operator_count", operators.to_string(), memo_span);
            push(
                "react.hook.body_primitive_result",
                (operators >= 1 && !calls && !memo.body.contains('{')).to_string(),
                memo_span,
            );
            push(
                "react.hook.deps_primitive",
                deps_primitive(&memo.deps).to_string(),
                memo_span,
            );
            push("react.hook.body_calls_function", calls.to_string(), memo_span);
        }
        None => push("react.hook.usememo", "false".to_string(), None),
    }

    let (expensive, work_in_usememo, render_cost) = rerender_signals(&lines);
    let work_span = expensive_work_span(&lines, expensive, work_in_usememo);
    push(
        "react.component.expensive_before_early_return",
        expensive.to_string(),
        work_span,
    );
    push("react.component.work_in_usememo", work_in_usememo.to_string(), work_span);
    push("react.component.render_cost", render_cost.to_string(), work_span);

    let mut reviews = Vec::new();
    if independent.sequence_independent {
        // 只有同 Block 内两两无引用、且无非声明形态的 await 才能证明独立 → R1 safe:true。
    } else if let Some((line, column)) = independent.review_span {
        if !in_loop && !text.contains("try {") {
            reviews.push(Review {
                rule_id: "react.async.parallel",
                file: file.to_string(),
                line: Some(line),
                column: Some(column),
                reason: "await dependency independence could not be proven",
            });
        }
    }
    if actionable_barrel.is_none() && !optimize_packages {
        if let Some(entry) = review_barrel {
            reviews.push(Review {
                rule_id: "react.bundle.barrel_imports",
                file: file.to_string(),
                line: Some(entry.span.0),
                column: Some(entry.span.1),
                reason: review_barrel_reason,
            });
        }
    }

    (out, reviews)
}

// ---------------------------------------------------------------- spans & scope

fn line_span(lines: &[&str], index: usize) -> (u32, u32) {
    let indent = lines
        .get(index)
        .map(|line| line.chars().take_while(|c| c.is_whitespace()).count())
        .unwrap_or(0);
    ((index + 1) as u32, (indent + 1) as u32)
}

fn span_at(line_index: usize, char_pos: usize) -> (u32, u32) {
    ((line_index + 1) as u32, (char_pos + 1) as u32)
}

fn first_substr_span(lines: &[&str], needle: &str) -> Option<(u32, u32)> {
    lines.iter().enumerate().find_map(|(index, line)| {
        line.find(needle)
            .map(|byte_pos| span_at(index, line[..byte_pos].chars().count()))
    })
}

fn first_any_substr_span(lines: &[&str], needles: &[&str]) -> Option<(u32, u32)> {
    needles.iter().filter_map(|needle| first_substr_span(lines, needle)).min()
}

fn line_substr_span(lines: &[&str], index: usize, needle: &str) -> Option<(u32, u32)> {
    lines.get(index).and_then(|line| {
        line.find(needle)
            .map(|byte_pos| span_at(index, line[..byte_pos].chars().count()))
    })
}

#[derive(Clone, PartialEq)]
enum AwaitKind {
    Decl,
    Return,
    Other,
}

#[derive(Clone)]
struct AwaitSite {
    line: usize,
    col: usize,
    kind: AwaitKind,
    bindings: Vec<String>,
    scope: Vec<usize>,
}

fn is_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '$'
}

fn decl_bindings(lhs: &str) -> Vec<String> {
    let mut rest = lhs.trim();
    for prefix in ["const ", "let ", "var "] {
        if let Some(after) = rest.strip_prefix(prefix) {
            rest = after.trim();
            break;
        }
    }
    if rest.starts_with('[') {
        if let Some(close) = rest.find(']') {
            return rest[1..close].split(',').filter_map(identifier).collect();
        }
    }
    if rest.starts_with('{') {
        if let Some(close) = rest.find('}') {
            return rest[1..close]
                .split(',')
                .filter_map(|part| {
                    let part = part.trim().trim_start_matches("...");
                    let name = part.split(':').next().unwrap_or(part);
                    identifier(name)
                })
                .collect();
        }
    }
    identifier(rest).into_iter().collect()
}

/// 轻量词法扫描：忽略字符串与行注释，记录每个 `await` 所在行/列、绑定名与花括号作用域。
fn await_sites(lines: &[&str]) -> Vec<AwaitSite> {
    let mut sites = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut block_id = 0usize;
    for (line_index, line) in lines.iter().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let mut quote: Option<char> = None;
        let mut i = 0usize;
        while i < chars.len() {
            let ch = chars[i];
            if let Some(q) = quote {
                if ch == '\\' {
                    i += 2;
                    continue;
                }
                if ch == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if ch == '\'' || ch == '"' || ch == '`' {
                quote = Some(ch);
                i += 1;
                continue;
            }
            if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            if ch == '{' {
                block_id += 1;
                stack.push(block_id);
                i += 1;
                continue;
            }
            if ch == '}' {
                stack.pop();
                i += 1;
                continue;
            }
            let boundary_before = i == 0 || !is_ident_char(chars[i - 1]);
            let keyword: String = chars[i..(i + 5).min(chars.len())].iter().collect();
            if keyword == "await" && boundary_before {
                let boundary_after = i + 5 >= chars.len()
                    || !is_ident_char(chars[i + 5]);
                if boundary_after {
                    let prefix: String = chars[..i].iter().collect();
                    let trimmed = prefix.trim();
                    let (kind, bindings) = if let Some(eq) = trimmed.rfind('=') {
                        let lhs = trimmed[..eq].trim();
                        if lhs.starts_with("const ")
                            || lhs.starts_with("let ")
                            || lhs.starts_with("var ")
                        {
                            (AwaitKind::Decl, decl_bindings(lhs))
                        } else if trimmed.starts_with("return") {
                            (AwaitKind::Return, Vec::new())
                        } else {
                            (AwaitKind::Other, Vec::new())
                        }
                    } else if trimmed.starts_with("return") {
                        (AwaitKind::Return, Vec::new())
                    } else {
                        (AwaitKind::Other, Vec::new())
                    };
                    sites.push(AwaitSite {
                        line: line_index,
                        col: i + 1,
                        kind,
                        bindings,
                        scope: stack.clone(),
                    });
                    i += 5;
                    continue;
                }
            }
            i += 1;
        }
    }
    sites
}

fn await_in_loop_span(lines: &[&str]) -> Option<(u32, u32)> {
    let mut stack: Vec<(usize, bool)> = Vec::new();
    let mut block_id = 0usize;
    for (line_index, line) in lines.iter().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let trimmed: String = chars.iter().collect();
        let trimmed = trimmed.trim_start();
        let loop_header = (trimmed.contains("for (")
            || trimmed.contains("for await")
            || trimmed.contains("while (")
            || trimmed.contains("do {"))
            && trimmed.contains('{');
        let mut quote: Option<char> = None;
        let mut i = 0usize;
        while i < chars.len() {
            let ch = chars[i];
            if let Some(q) = quote {
                if ch == '\\' {
                    i += 2;
                    continue;
                }
                if ch == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if ch == '\'' || ch == '"' || ch == '`' {
                quote = Some(ch);
                i += 1;
                continue;
            }
            if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            if ch == '{' {
                block_id += 1;
                stack.push((block_id, loop_header));
                i += 1;
                continue;
            }
            if ch == '}' {
                stack.pop();
                i += 1;
                continue;
            }
            let boundary_before = i == 0 || !is_ident_char(chars[i - 1]);
            let keyword: String = chars[i..(i + 5).min(chars.len())].iter().collect();
            if keyword == "await"
                && boundary_before
                && (i + 5 >= chars.len() || !is_ident_char(chars[i + 5]))
                && stack.iter().any(|(_, is_loop)| *is_loop)
            {
                return Some(span_at(line_index, i));
            }
            i += 1;
        }
    }
    None
}

fn first_await_span(lines: &[&str]) -> Option<(u32, u32)> {
    await_sites(lines).first().map(|site| span_at(site.line, site.col - 1))
}

// ---------------------------------------------------------------- await facts

fn count_awaits(lines: &[&str]) -> i64 {
    await_sites(lines).len() as i64
}

struct Independence {
    sequence_independent: bool,
    has_dependency: bool,
    dependency_span: Option<(u32, u32)>,
    spans: Vec<(u32, u32)>,
    review_span: Option<(u32, u32)>,
}

/// 保守数据独立判定（R1）：
/// - 仅同一词法块（同一花括号栈）内 >=2 个 await 才构成候选；
/// - 后一个 await 或其中间语句引用前序 await 绑定/派生变量即视为有依赖；
/// - 只有全部 await 为声明/末尾 return 形态、且块内无控制流与任何引用时，才证明独立；
/// - 其余无依赖证据但无法证明的情形只产生 needs_review 候选，不给 safe 建议。
fn await_independence(
    lines: &[&str],
    _file: &str,
    _not_in_loop: bool,
    _same_try: bool,
) -> Independence {
    let sites = await_sites(lines);
    let mut groups: Vec<(Vec<usize>, Vec<&AwaitSite>)> = Vec::new();
    for site in &sites {
        if let Some((_, group)) = groups.iter_mut().find(|(scope, _)| *scope == site.scope) {
            group.push(site);
        } else {
            groups.push((site.scope.clone(), vec![site]));
        }
    }
    let mut result = Independence {
        sequence_independent: false,
        has_dependency: false,
        dependency_span: None,
        spans: Vec::new(),
        review_span: None,
    };
    let mut proven: Option<Independence> = None;
    let mut unproven_no_dep: Option<(u32, u32)> = None;
    for (_, group) in groups {
        if group.len() < 2 {
            continue;
        }
        let first_line = group[0].line;
        let last_line = group[group.len() - 1].line;
        let scope_end = group
            .iter()
            .map(|site| scope_end_line(lines, site))
            .max()
            .unwrap_or(last_line);
        let mut scan_end = last_line;
        for site in &group {
            scan_end = scan_end.max(await_statement_end_line(
                lines, site.line, site.col, scope_end,
            ));
        }
        let scan_end = scan_end.min(scope_end);
        let mut derived: Vec<String> = group[0].bindings.clone();
        let mut dependency = false;
        let mut ambiguous = false;
        let mut dependency_span = None;
        let mut control_flow = false;
        let mut unsupported = false;
        for site in &group {
            if !matches!(site.kind, AwaitKind::Decl | AwaitKind::Return) {
                unsupported = true;
            }
            if matches!(site.kind, AwaitKind::Return) && site.line != last_line {
                unsupported = true;
            }
        }
        for line_index in (first_line + 1)..=scan_end {
            let line = lines.get(line_index).copied().unwrap_or("");
            let trimmed = line.trim_start();
            let is_await_line = group.iter().any(|site| site.line == line_index);
            let in_await_stmt = group.iter().any(|site| {
                line_index >= site.line
                    && line_index
                        <= await_statement_end_line(lines, site.line, site.col, scope_end)
            });
            if !trimmed.starts_with("//") {
                if is_control_flow_line(trimmed) && !trimmed.starts_with("return") {
                    control_flow = true;
                }
                if derived.iter().any(|name| references(line, name)) {
                    let is_decl = trimmed.starts_with("const ")
                        || trimmed.starts_with("let ")
                        || trimmed.starts_with("var ");
                    // 等待语句的多行参数、控制流条件或中间声明引用前序 await 结果，
                    // 都构成真实数据/控制依赖；不能被当作“不确定”而继续给建议。
                    if is_await_line || is_decl || in_await_stmt || is_control_flow_line(trimmed) {
                        dependency = true;
                        if dependency_span.is_none() {
                            dependency_span = Some(line_span(lines, line_index));
                        }
                    } else {
                        ambiguous = true;
                    }
                }
            }
            for site in group.iter().filter(|site| site.line == line_index) {
                if !site.bindings.is_empty() {
                    for name in &site.bindings {
                        if !derived.contains(name) {
                            derived.push(name.clone());
                        }
                    }
                } else if site.kind == AwaitKind::Return {
                    // return await 不产生新绑定，但后续语句（若有）引用旧绑定时已由行扫描捕获。
                }
            }
        }
        let first_span = span_at(group[0].line, group[0].col - 1);
        if dependency {
            result.has_dependency = true;
            if result.dependency_span.is_none() {
                result.dependency_span = dependency_span.or(Some(first_span));
            }
            continue;
        }
        if !unsupported && !control_flow && !ambiguous {
            if proven.is_none() {
                proven = Some(Independence {
                    sequence_independent: true,
                    has_dependency: false,
                    dependency_span: None,
                    spans: group
                        .iter()
                        .map(|site| span_at(site.line, site.col - 1))
                        .collect(),
                    review_span: None,
                });
            }
            continue;
        }
        if unproven_no_dep.is_none() {
            unproven_no_dep = Some(first_span);
        }
    }
    if let Some(proven) = proven {
        return proven;
    }
    if !result.has_dependency {
        result.review_span = unproven_no_dep;
    }
    result
}

/// `const x = await ...` / `const [a, b] = await Promise.all(...)` 的绑定名。
fn await_bindings(lines: &[&str]) -> Vec<(usize, Vec<String>)> {
    let mut out = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            continue;
        }
        let declarator = match trimmed
            .strip_prefix("const ")
            .or_else(|| trimmed.strip_prefix("let "))
            .or_else(|| trimmed.strip_prefix("var "))
        {
            Some(rest) => rest,
            None => continue,
        };
        let (head, value) = match declarator.split_once('=') {
            Some((head, value)) => (head.trim(), value.trim_start()),
            None => continue,
        };
        if !value.starts_with("await ") && !value.starts_with("await(") {
            continue;
        }
        let names: Vec<String> = match (head.find('['), head.find(']')) {
            (Some(open), Some(close)) if close > open => {
                head[open + 1..close].split(',').filter_map(identifier).collect()
            }
            _ => head
                .split(':')
                .next()
                .unwrap_or(head)
                .trim()
                .split(',')
                .filter_map(identifier)
                .collect(),
        };
        if !names.is_empty() {
            out.push((index, names));
        }
    }
    out
}

fn promise_all(lines: &[&str]) -> Option<(usize, usize)> {
    for (index, line) in lines.iter().enumerate() {
        if let Some(position) = line.find("Promise.all(") {
            let args = &line[position + "Promise.all(".len()..];
            let inner = args.trim_start();
            let inner = inner.strip_prefix('[').unwrap_or(inner);
            let close = inner.find(']').unwrap_or(inner.len());
            let count = top_level_split(&inner[..close], ',').len();
            return Some((index, count.max(1)));
        }
    }
    None
}

fn destructured_names(line: &str) -> Vec<String> {
    match (line.find('['), line.find(']')) {
        (Some(open), Some(close)) if close > open => line[open + 1..close]
            .split(',')
            .filter_map(|part| identifier(part))
            .collect(),
        _ => Vec::new(),
    }
}

fn prestarted_promise(lines: &[&str], awaits: &[(usize, Vec<String>)]) -> bool {
    let first_await = awaits.first().map(|(line, _)| *line).unwrap_or(usize::MAX);
    lines.iter().take(first_await).any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("const ") && trimmed.contains("=") && !trimmed.contains("await")
    })
}

fn flag_guard(lines: &[&str], awaits: &[(usize, Vec<String>)]) -> (&'static str, bool, bool) {
    let first_await = match awaits.first() {
        Some((line, _)) => *line,
        None => return ("none", false, false),
    };
    let early_guard = lines
        .iter()
        .take(first_await)
        .any(|line| line.trim_start().starts_with("if ("));
    if early_guard {
        return ("guard_first", false, false);
    }
    for (line, names) in awaits {
        for candidate in lines.iter().skip(line + 1) {
            let trimmed = candidate.trim_start();
            if !trimmed.starts_with("if (") {
                continue;
            }
            let test = trimmed.trim_start_matches("if (").trim();
            let head = test.split("&&").next().unwrap_or("").trim();
            if names.iter().any(|name| head.contains(name.as_str())) {
                let operand = test.split("&&").nth(1).map(str::trim).unwrap_or("");
                let cheap = !operand.is_empty()
                    && !operand.contains('(')
                    && !operand.contains("await ");
                let independent =
                    cheap && !names.iter().any(|name| references(operand, name));
                return ("await_first", cheap, independent);
            }
        }
    }
    ("none", false, false)
}

fn scope_end_line(lines: &[&str], site: &AwaitSite) -> usize {
    let start_depth = site.scope.len() as i32;
    let mut depth = start_depth;
    for (index, line) in lines.iter().enumerate().skip(site.line) {
        let chars: Vec<char> = line.chars().collect();
        let begin = if index == site.line { site.col.saturating_sub(1) } else { 0 };
        let mut quote: Option<char> = None;
        let mut i = begin;
        while i < chars.len() {
            let ch = chars[i];
            if let Some(q) = quote {
                if ch == '\\' {
                    i += 2;
                    continue;
                }
                if ch == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if ch == '\'' || ch == '"' || ch == '`' {
                quote = Some(ch);
                i += 1;
                continue;
            }
            if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth < start_depth {
                    return index.saturating_sub(1);
                }
            }
            i += 1;
        }
    }
    lines.len().saturating_sub(1)
}

fn defer_candidate(lines: &[&str]) -> (i64, bool) {
    let sites = await_sites(lines);
    for site in &sites {
        let names = &site.bindings;
        if names.is_empty() {
            continue;
        }
        let line = site.line;
        let end_line = scope_end_line(lines, site);
        let uses: Vec<usize> = lines
            .iter()
            .enumerate()
            .skip(line + 1)
            .take(end_line.saturating_sub(line))
            .filter(|(_, text)| names.iter().any(|name| references(text, name)))
            .map(|(index, _)| index)
            .collect();
        let last_use = match uses.last() {
            Some(last) => *last,
            None => continue,
        };
        let guard = lines
            .iter()
            .enumerate()
            .skip(line + 1)
            .take(last_use.saturating_sub(line + 1))
            .find(|(_, text)| {
                let trimmed = text.trim_start();
                (trimmed.contains("return ") || trimmed.contains("throw ")) && trimmed.starts_with("if ")
            });
        if let Some((guard_line, _)) = guard {
            let guard_mentions = names.iter().any(|name| references(lines[guard_line], name));
            if !guard_mentions {
                return (uses.len().max(1) as i64, true);
            }
            return (uses.len().max(1) as i64, false);
        }
    }
    (0, false)
}

// ---------------------------------------------------------------- react facts

fn is_root_layout(file: &str) -> bool {
    file.ends_with("app/layout.tsx")
        || file.ends_with("app/layout.jsx")
        || file.ends_with("app/layout.ts")
        || file.ends_with("pages/_app.tsx")
        || file.ends_with("pages/_app.jsx")
}

fn function_body_end_line(lines: &[&str], start_line: usize) -> usize {
    let mut paren = 0i32;
    let mut depth = 0i32;
    let mut body_started = false;
    for (index, line) in lines.iter().enumerate().skip(start_line) {
        let chars: Vec<char> = line.chars().collect();
        let mut quote: Option<char> = None;
        let mut i = 0usize;
        while i < chars.len() {
            let ch = chars[i];
            if let Some(q) = quote {
                if ch == '\\' {
                    i += 2;
                    continue;
                }
                if ch == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if ch == '\'' || ch == '"' || ch == '`' {
                quote = Some(ch);
                i += 1;
                continue;
            }
            if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            if ch == '(' {
                paren += 1;
            } else if ch == ')' {
                paren -= 1;
            } else if ch == '{' {
                if !body_started {
                    if paren == 0 {
                        body_started = true;
                        depth = 1;
                    }
                } else {
                    depth += 1;
                }
            } else if ch == '}' && body_started {
                depth -= 1;
                if depth <= 0 {
                    return index;
                }
            }
            i += 1;
        }
    }
    lines.len().saturating_sub(1)
}

fn first_jsx_return_line(lines: &[&str]) -> Option<usize> {
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            continue;
        }
        let Some(after) = trimmed.strip_prefix("return") else {
            continue;
        };
        let after = after.trim_start();
        if after.starts_with('<') {
            return Some(index);
        }
        if let Some(rest) = after.strip_prefix('(') {
            let rest = rest.trim_start();
            if rest.starts_with('<') {
                return Some(index);
            }
            for next in lines.iter().skip(index + 1) {
                let text = next.trim_start();
                if text.is_empty() || text.starts_with("//") {
                    continue;
                }
                if text.starts_with('<') {
                    return Some(index);
                }
                break;
            }
        }
    }
    None
}

/// 在同一 async 函数块内确认「返回 JSX」与「JSX 前有 await」，
/// 避免把 `return (` 返回数组的数据函数或注释里的 await 误判为组件。
fn async_component(lines: &[&str]) -> (bool, bool, Option<(u32, u32)>) {
    let mut is_component = false;
    let mut awaits_before_jsx = false;
    let mut span = None;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") || !trimmed.contains("async function") {
            continue;
        }
        let end = function_body_end_line(lines, index);
        let body = &lines[index..=end];
        let Some(jsx) = first_jsx_return_line(body) else {
            continue;
        };
        is_component = true;
        if span.is_none() {
            span = line_substr_span(lines, index, "async function")
                .or_else(|| Some(line_span(lines, index)));
        }
        if let Some(first) = await_sites(body).first() {
            if first.line < jsx {
                awaits_before_jsx = true;
            }
        }
    }
    (is_component, awaits_before_jsx, span)
}

fn is_control_flow_line(trimmed: &str) -> bool {
    let t = trimmed.trim_start();
    if t.starts_with("//") {
        return false;
    }
    [
        "if ", "if(", "for ", "for(", "while ", "while(", "switch ", "switch(", "try", "catch",
        "else", "return", "throw",
    ]
    .iter()
    .any(|prefix| t.starts_with(prefix))
}

fn parse_semver_prefix(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, '^' | '~' | '>' | '<' | '=' | 'v')
    });
    let mut nums = [0u32; 3];
    let mut count = 0usize;
    for part in trimmed.split(['.', '-', '+']) {
        if count >= 3 {
            break;
        }
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            if count == 0 {
                return None;
            }
            break;
        }
        nums[count] = digits.parse().ok()?;
        count += 1;
    }
    if count == 0 {
        None
    } else {
        Some((nums[0], nums[1], nums[2]))
    }
}

fn parse_next_version(manifest: &str) -> Option<(u32, u32, u32)> {
    let needle = "\"next\"";
    let mut offset = 0usize;
    while let Some(rel) = manifest[offset..].find(needle) {
        let pos = offset + rel;
        let after = manifest[pos + needle.len()..].trim_start();
        if let Some(rest) = after.strip_prefix(':') {
            let rest = rest.trim_start();
            if let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let tail = &rest[quote.len_utf8()..];
                if let Some(end) = tail.find(quote) {
                    if let Some(version) = parse_semver_prefix(&tail[..end]) {
                        return Some(version);
                    }
                }
            }
        }
        offset = pos + needle.len();
    }
    None
}

fn next_version_has_defaults(version: Option<(u32, u32, u32)>) -> bool {
    version.is_some_and(|version| version >= NEXT_OPTIMIZE_DEFAULTS_SINCE)
}

fn has_route_loading_boundary(root: &Path, file: &str) -> bool {
    let path = Path::new(file);
    let basename = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
    // loading.tsx 包裹同段 page（以及子段），不包裹同层 layout。
    if !basename.starts_with("page.") {
        return false;
    }
    let parent = path.parent().unwrap_or(Path::new(""));
    let directory = root.join(parent);
    ["loading.tsx", "loading.ts", "loading.jsx", "loading.js"]
        .iter()
        .any(|candidate| directory.join(candidate).is_file())
}

fn is_route_file(file: &str) -> bool {
    ["/route.ts", "/route.js", "/route.tsx", "/route.jsx"]
        .iter()
        .any(|suffix| file.ends_with(suffix))
        || ["route.ts", "route.js", "route.tsx", "route.jsx"].contains(&file)
}

fn await_statement_end_line(
    lines: &[&str],
    line: usize,
    col: usize,
    scope_end: usize,
) -> usize {
    let mut balance = 0i32;
    let mut saw_delimiter = false;
    let last = scope_end.min(lines.len().saturating_sub(1));
    for index in line..=last {
        let chars: Vec<char> = lines[index].chars().collect();
        let start = if index == line { col.saturating_sub(1) } else { 0 };
        let mut quote: Option<char> = None;
        let mut i = start;
        while i < chars.len() {
            let ch = chars[i];
            if let Some(q) = quote {
                if ch == '\\' {
                    i += 2;
                    continue;
                }
                if ch == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if ch == '\'' || ch == '"' || ch == '`' {
                quote = Some(ch);
                i += 1;
                continue;
            }
            if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            match ch {
                '(' | '[' | '{' => {
                    balance += 1;
                    saw_delimiter = true;
                }
                ')' | ']' | '}' => {
                    balance -= 1;
                    saw_delimiter = true;
                }
                ';' if balance <= 0 => return index,
                _ => {}
            }
            i += 1;
        }
        if saw_delimiter && balance <= 0 {
            return index;
        }
        if !saw_delimiter {
            let trimmed_end = lines[index].trim_end();
            if trimmed_end.ends_with("await")
                || trimmed_end.ends_with('.')
                || trimmed_end.ends_with('+')
                || trimmed_end.ends_with('?')
            {
                continue;
            }
            return index;
        }
    }
    last
}

fn await_expression_references_tainted(
    lines: &[&str],
    site: &AwaitSite,
    tainted: &[String],
    handler_end: usize,
) -> bool {
    if tainted.is_empty() {
        return false;
    }
    let end = await_statement_end_line(lines, site.line, site.col, handler_end);
    for index in site.line..=end {
        let text: String = if index == site.line {
            lines[index].chars().skip(site.col.saturating_sub(1)).collect()
        } else {
            lines[index].to_string()
        };
        if tainted.iter().any(|name| references(&text, name)) {
            return true;
        }
    }
    false
}

fn propagate_decl_taint(trimmed: &str, tainted: &mut Vec<String>) {
    let mut rest = trimmed;
    let stripped = if let Some(after) = rest.strip_prefix("const ") {
        rest = after;
        true
    } else if let Some(after) = rest.strip_prefix("let ") {
        rest = after;
        true
    } else if let Some(after) = rest.strip_prefix("var ") {
        rest = after;
        true
    } else {
        false
    };
    if !stripped {
        return;
    }
    let Some((lhs, rhs)) = rest.split_once('=') else {
        return;
    };
    if tainted.iter().any(|name| references(rhs, name)) {
        for name in decl_bindings(lhs) {
            if !tainted.contains(&name) {
                tainted.push(name);
            }
        }
    }
}

struct RouteHandler {
    start_line: usize,
    end_line: usize,
    span: (u32, u32),
}

fn route_handler_starts(trimmed: &str, method: &str) -> bool {
    for prefix in ["export async function ", "export function "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            if let Some(after) = rest.strip_prefix(method) {
                let next = after.chars().next();
                if next.is_none()
                    || matches!(next, Some('(') | Some('<') | Some(' ') | Some('\t'))
                {
                    return true;
                }
            }
        }
    }
    for prefix in ["export const ", "export let ", "export var "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            if let Some(after) = rest.strip_prefix(method) {
                let next = after.chars().next();
                if next.is_none() || matches!(next, Some(' ') | Some('\t') | Some(':')) {
                    if let Some(eq) = after.find('=') {
                        let rhs = after[eq + 1..].trim_start();
                        if rhs.starts_with("async") || rhs.starts_with("function") {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

fn route_handlers(lines: &[&str]) -> Vec<RouteHandler> {
    let mut handlers = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            continue;
        }
        for method in ROUTE_METHODS {
            if route_handler_starts(trimmed, method) {
                let end_line = function_body_end_line(lines, index);
                let span = line_substr_span(lines, index, method)
                    .unwrap_or_else(|| line_span(lines, index));
                handlers.push(RouteHandler { start_line: index, end_line, span });
                break;
            }
        }
    }
    handlers
}

fn handler_has_provable_independent_await(
    lines: &[&str],
    handler: &RouteHandler,
    sites: &[&AwaitSite],
) -> bool {
    if sites.len() < 3 {
        return false;
    }
    let mut tainted: Vec<String> = Vec::new();
    let mut control_before = false;
    let mut tainted_used_before = false;
    let mut seen_awaits = 0usize;
    for line_index in handler.start_line..=handler.end_line {
        let line = lines.get(line_index).copied().unwrap_or("");
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            continue;
        }
        let sites_here: Vec<&AwaitSite> = sites
            .iter()
            .copied()
            .filter(|site| site.line == line_index)
            .collect();
        if !control_before && !tainted_used_before && !is_control_flow_line(trimmed) {
            for site in &sites_here {
                if seen_awaits > 0
                    && !await_expression_references_tainted(lines, site, &tainted, handler.end_line)
                {
                    return true;
                }
                seen_awaits += 1;
            }
        } else {
            seen_awaits += sites_here.len();
        }
        let refs_tainted =
            !tainted.is_empty() && tainted.iter().any(|name| references(line, name));
        if is_control_flow_line(trimmed) {
            control_before = true;
        }
        if refs_tainted {
            tainted_used_before = true;
        }
        for site in &sites_here {
            for name in &site.bindings {
                if !tainted.contains(name) {
                    tainted.push(name.clone());
                }
            }
        }
        propagate_decl_taint(trimmed, &mut tainted);
    }
    false
}

struct RouteAnalysis {
    handler_found: bool,
    span: Option<(u32, u32)>,
    waterfall: i64,
    parallelizable_prefix: bool,
}

fn analyze_route_file(lines: &[&str]) -> RouteAnalysis {
    let handlers = route_handlers(lines);
    if handlers.is_empty() {
        return RouteAnalysis {
            handler_found: false,
            span: None,
            waterfall: 0,
            parallelizable_prefix: false,
        };
    }
    let all_sites = await_sites(lines);
    let mut first_span = None;
    let mut max_count = 0i64;
    for handler in &handlers {
        let sites: Vec<&AwaitSite> = all_sites
            .iter()
            .filter(|site| site.line >= handler.start_line && site.line <= handler.end_line)
            .collect();
        if first_span.is_none() {
            first_span = Some(handler.span);
        }
        let count = sites.len() as i64;
        max_count = max_count.max(count);
        if count >= 3 && handler_has_provable_independent_await(lines, handler, &sites) {
            return RouteAnalysis {
                handler_found: true,
                span: Some(handler.span),
                waterfall: count,
                parallelizable_prefix: true,
            };
        }
    }
    RouteAnalysis {
        handler_found: true,
        span: first_span,
        waterfall: max_count,
        parallelizable_prefix: false,
    }
}

struct ImportEntry {
    source: String,
    span: (u32, u32),
    type_only: bool,
    named_runtime: i64,
}

fn import_statement_complete(statement: &str) -> bool {
    let trimmed = statement.trim();
    let Some(rest) = trimmed.strip_prefix("import") else {
        return true;
    };
    let rest = rest.trim_start();
    if rest.starts_with('"') || rest.starts_with('\'') {
        return quoted(rest).is_some();
    }
    trimmed
        .rfind(" from ")
        .and_then(|pos| quoted(&trimmed[pos + " from ".len()..]))
        .is_some()
}

fn is_type_specifier(specifier: &str) -> bool {
    let trimmed = specifier.trim();
    trimmed
        .strip_prefix("type ")
        .or_else(|| trimmed.strip_prefix("type\t"))
        .is_some_and(|rest| !rest.trim().is_empty())
}

fn parse_import_statement(statement: &str) -> Option<(String, bool, i64)> {
    let rest = statement.trim().strip_prefix("import")?.trim_start();
    if rest.starts_with('"') || rest.starts_with('\'') {
        return Some((quoted(rest)?, false, 0));
    }
    let from = rest.rfind(" from ")?;
    let source = quoted(&rest[from + " from ".len()..])?;
    let mut clause = rest[..from].trim();
    let mut type_only = false;
    if let Some(after) = clause.strip_prefix("type") {
        if after.starts_with(char::is_whitespace) || after.starts_with('{') {
            type_only = true;
            clause = after.trim_start();
        }
    }
    if type_only {
        return Some((source, true, 0));
    }
    let named = match (clause.find('{'), clause.find('}')) {
        (Some(open), Some(close)) if close > open => top_level_split(&clause[open + 1..close], ',')
            .into_iter()
            .filter(|part| !part.trim().is_empty() && !is_type_specifier(part))
            .count() as i64,
        _ => 0,
    };
    Some((source, false, named))
}

fn import_entries(lines: &[&str]) -> Vec<ImportEntry> {
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < lines.len() {
        let trimmed = lines[index].trim();
        if !trimmed.starts_with("import ") {
            index += 1;
            continue;
        }
        let start = index;
        let mut statement = trimmed.trim_end_matches(';').trim().to_string();
        let mut end = index;
        while !import_statement_complete(&statement)
            && end + 1 < lines.len()
            && end - start < 500
        {
            end += 1;
            statement.push(' ');
            statement.push_str(lines[end].trim().trim_end_matches(';').trim());
        }
        if let Some((source, type_only, named_runtime)) = parse_import_statement(&statement) {
            out.push(ImportEntry {
                source,
                span: line_span(lines, start),
                type_only,
                named_runtime,
            });
        }
        index = end + 1;
    }
    out
}

fn dynamic_nonliteral_span(lines: &[&str]) -> Option<(u32, u32)> {
    for (index, line) in lines.iter().enumerate() {
        if dynamic_nonliteral(line) {
            if let Some(pos) = line.find("import(") {
                return Some(span_at(index, line[..pos].chars().count()));
            }
        }
    }
    None
}

fn literal_loader_span(lines: &[&str]) -> Option<(u32, u32)> {
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let has_arrow_import = trimmed.contains("=>") && trimmed.contains("import(");
        let keyed = trimmed
            .split_once(':')
            .map(|(key, _)| {
                !key.is_empty()
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '\'')
            })
            .unwrap_or(false);
        if has_arrow_import && keyed {
            let pos = line.find("import(").or_else(|| line.find("=>")).unwrap_or(0);
            return Some(span_at(index, line[..pos].chars().count()));
        }
    }
    None
}

fn variable_path_span(lines: &[&str]) -> Option<(u32, u32)> {
    for (index, line) in lines.iter().enumerate() {
        if variable_path_segment(line) {
            let markers = ["path.join(", "path.resolve(", "fs.readFile(", "fs.readFileSync("];
            let pos = markers.iter().filter_map(|marker| line.find(marker)).min().unwrap_or(0);
            return Some(span_at(index, line[..pos].chars().count()));
        }
    }
    None
}

fn expensive_work_span(lines: &[&str], expensive: bool, work_in_usememo: bool) -> Option<(u32, u32)> {
    let memo_range = memo_line_range(lines);
    let guard_line = lines.iter().enumerate().position(|(index, line)| {
        let trimmed = line.trim_start();
        trimmed.starts_with("if (") && trimmed.contains("return") && !inside(&memo_range, index)
    });
    let guard = guard_line.unwrap_or(lines.len());
    let mut candidate = None;
    for (index, line) in lines.iter().enumerate() {
        if index >= guard || !is_work_line(line) {
            continue;
        }
        if expensive && !inside(&memo_range, index) {
            candidate = Some(line_span(lines, index));
            break;
        }
        if work_in_usememo && inside(&memo_range, index) {
            candidate = Some(line_span(lines, index));
            break;
        }
    }
    candidate.or_else(|| {
        lines
            .iter()
            .enumerate()
            .find(|(_, line)| is_work_line(line))
            .map(|(index, _)| line_span(lines, index))
    })
}

fn is_barrel(root: &Path, file: &str, source: &str) -> bool {
    if BARREL_PACKAGES.contains(&source)
        || source == "@heroicons/react"
        || source.starts_with("@heroicons/react/")
    {
        return true;
    }
    if !source.starts_with('.') {
        return false;
    }
    let parent = Path::new(file).parent().unwrap_or(Path::new(""));
    let target = normalize(&parent.join(source));
    if target.extension().is_some() {
        return false;
    }
    let absolute = root.join(&target);
    absolute.is_dir()
        && SOURCE_EXT
            .iter()
            .any(|extension| absolute.join(format!("index.{extension}")).is_file())
}

/// Next 15 默认已按成员改写导入的包：直接从 barrel 候选中排除。
fn is_next_default_optimized(source: &str) -> bool {
    source == "@heroicons/react"
        || source.starts_with("@heroicons/react/")
        || NEXT_DEFAULT_OPTIMIZED.contains(&source)
}

fn is_heavy(source: &str) -> bool {
    HEAVY_EXACT.contains(&source) || HEAVY_PREFIX.iter().any(|prefix| source.starts_with(prefix))
}

fn is_noncritical(source: &str) -> bool {
    NONCRITICAL_EXACT.contains(&source)
        || NONCRITICAL_PREFIX
            .iter()
            .any(|prefix| source.starts_with(prefix))
}

fn dynamic_nonliteral(text: &str) -> bool {
    let mut rest = text;
    while let Some(position) = rest.find("import(") {
        let after = rest[position + "import(".len()..].trim_start();
        let literal = after.starts_with('\'') || after.starts_with('"');
        if !literal {
            return true;
        }
        rest = &rest[position + "import(".len()..];
    }
    false
}

fn literal_loader_map(lines: &[&str]) -> bool {
    lines.iter().any(|line| {
        let trimmed = line.trim_start();
        let has_arrow_import = trimmed.contains("=>") && trimmed.contains("import(");
        let keyed = trimmed
            .split_once(':')
            .map(|(key, _)| {
                !key.is_empty()
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '\'')
            })
            .unwrap_or(false);
        has_arrow_import && keyed
    })
}

fn variable_path_segment(text: &str) -> bool {
    for marker in ["path.join(", "path.resolve(", "fs.readFile(", "fs.readFileSync("] {
        let mut rest = text;
        while let Some(position) = rest.find(marker) {
            let args_start = position + marker.len();
            let args = balanced(&rest[args_start..]);
            let variable = top_level_split(&args, ',')
                .iter()
                .map(|arg| arg.trim())
                .any(|arg| {
                    !arg.is_empty()
                        && !arg.starts_with('\'')
                        && !arg.starts_with('"')
                        && !arg.starts_with('`')
                        && arg != "process.cwd()"
                        && arg != "__dirname"
                });
            if variable {
                return true;
            }
            rest = &rest[args_start..];
        }
    }
    false
}

struct Memo {
    body: String,
    deps: String,
}

fn memo_body(text: &str) -> Option<Memo> {
    let position = text.find("useMemo(")?;
    let inner = balanced(&text[position + "useMemo(".len()..]);
    let arrow = inner.find("=>")?;
    let after = &inner[arrow + 2..];
    let mut depth = 0i32;
    let mut last_group: Option<(usize, usize)> = None;
    let mut quote: Option<char> = None;
    let bytes: Vec<char> = after.chars().collect();
    let mut open_at = 0usize;
    for (index, ch) in bytes.iter().enumerate() {
        if let Some(q) = quote {
            if *ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' | '`' => quote = Some(*ch),
            '(' | '{' | '[' => {
                if *ch == '[' && depth == 0 {
                    open_at = index;
                }
                depth += 1;
            }
            ')' | '}' | ']' => {
                depth -= 1;
                if *ch == ']' && depth == 0 {
                    last_group = Some((open_at, index));
                }
            }
            ',' if depth == 0 => {
                last_group = None;
            }
            _ => {}
        }
    }
    let (open, close) = last_group?;
    let deps: String = bytes[open + 1..close].iter().collect();
    let body: String = bytes[..open].iter().collect();
    let body = body.trim().trim_end_matches(',').trim().to_string();
    Some(Memo { body, deps })
}

fn operator_count(body: &str) -> i64 {
    let chars: Vec<char> = body.chars().collect();
    let mut count = 0i64;
    let mut index = 0usize;
    let mut quote: Option<char> = None;
    while index < chars.len() {
        let ch = chars[index];
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            index += 1;
            continue;
        }
        match ch {
            '\'' | '"' | '`' => {
                quote = Some(ch);
                index += 1;
            }
            '&' | '|' | '=' | '!' | '<' | '>' => {
                let pair: String = chars[index..(index + 2).min(chars.len())].iter().collect();
                if matches!(pair.as_str(), "&&" | "||" | "==" | "!=" | "<=" | ">=") {
                    count += 1;
                    index += 2;
                } else if ch == '=' || ch == '!' || ch == '<' || ch == '>' {
                    if ch != '=' {
                        count += 1;
                    }
                    index += 1;
                } else {
                    index += 1;
                }
            }
            '?' | '+' | '-' | '*' | '/' | '%' => {
                count += 1;
                index += 1;
            }
            '.' => index += 1,
            _ => index += 1,
        }
    }
    count
}

fn deps_primitive(deps: &str) -> bool {
    let parts = top_level_split(deps, ',');
    !parts.is_empty()
        && parts.iter().all(|part| {
            let trimmed = part.trim();
            !trimmed.is_empty()
                && !trimmed.contains('(')
                && !trimmed.contains('{')
                && !trimmed.contains('[')
                && trimmed
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'))
        })
}

fn rerender_signals(lines: &[&str]) -> (bool, bool, &'static str) {
    let memo_range = memo_line_range(lines);
    let guard_line = lines.iter().enumerate().position(|(index, line)| {
        let trimmed = line.trim_start();
        trimmed.starts_with("if (") && trimmed.contains("return") && !inside(&memo_range, index)
    });
    let work_lines: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(index, line)| !inside(&memo_range, *index) && is_work_line(line))
        .map(|(index, _)| index)
        .collect();

    // 早退 guard 之前、且在 useMemo 之外的昂贵工作 = R11 的 pred；
    // 若这段工作整体被 useMemo 包住，则落到 work_in_usememo（F28）。
    let (before_guard, in_memo_before_guard): (Vec<usize>, Vec<usize>) = match guard_line {
        Some(guard) => (
            work_lines.iter().copied().filter(|line| *line < guard).collect(),
            lines
                .iter()
                .enumerate()
                .filter(|(index, line)| {
                    *index < guard && inside(&memo_range, *index) && is_work_line(line)
                })
                .map(|(index, _)| index)
                .collect(),
        ),
        None => (Vec::new(), Vec::new()),
    };
    let expensive = !before_guard.is_empty();
    let work_in_usememo = before_guard.is_empty() && !in_memo_before_guard.is_empty();
    let signals = lines.iter().filter(|line| is_work_line(line)).count();
    let render_cost = if signals >= 2 { "high" } else { "low" };
    (expensive, work_in_usememo, render_cost)
}

fn is_work_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("//")
        || trimmed.starts_with("return")
        || trimmed.starts_with("type ")
        || trimmed.starts_with("interface ")
        || trimmed.starts_with("export type ")
        || trimmed.starts_with("export interface ")
        || trimmed.starts_with("import ")
        || trimmed.starts_with("declare ")
    {
        return false;
    }
    [".map(", ".filter(", ".reduce(", "Array.from(", "= {", "new "]
        .iter()
        .any(|needle| trimmed.contains(needle))
}

fn memo_line_range(lines: &[&str]) -> Option<(usize, usize)> {
    let start = lines.iter().position(|line| line.contains("useMemo("))?;
    let first = occurrences(lines[start], "(") - occurrences(lines[start], ")");
    if first <= 0 {
        return Some((start, start));
    }
    let mut depth = first;
    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        depth += occurrences(line, "(") - occurrences(line, ")");
        if depth <= 0 {
            return Some((start, index));
        }
    }
    Some((start, lines.len().saturating_sub(1)))
}

fn inside(range: &Option<(usize, usize)>, index: usize) -> bool {
    match range {
        Some((start, end)) => index >= *start && index <= *end,
        None => false,
    }
}

// ---------------------------------------------------------------- utilities

fn walk(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    let mut collected: Vec<_> = entries.filter_map(Result::ok).collect();
    collected.sort_by_key(|entry| entry.file_name());
    for entry in collected {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {
                if !IGNORED_DIRS.contains(&name.as_str()) {
                    walk(root, &path, files);
                }
            }
            Ok(kind) if kind.is_file() => {
                let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");
                if SOURCE_EXT.contains(&extension) {
                    let relative = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .components()
                        .filter_map(|component| match component {
                            std::path::Component::Normal(part) => {
                                Some(part.to_string_lossy().into_owned())
                            }
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                        .join("/");
                    files.push((relative, path));
                }
            }
            _ => {}
        }
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn balanced(text: &str) -> String {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for (index, ch) in text.char_indices() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' | '`' => quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                if ch == ')' && depth == 0 {
                    return text[..index].to_string();
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    text.to_string()
}

fn top_level_split(text: &str, separator: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        if let Some(q) = quote {
            current.push(ch);
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' | '`' => {
                quote = Some(ch);
                current.push(ch);
            }
            '(' | '[' | '{' => {
                depth += 1;
                current.push(ch);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                current.push(ch);
            }
            c if c == separator && depth == 0 => {
                if !current.trim().is_empty() {
                    parts.push(current.trim().to_string());
                }
                current.clear();
            }
            c => current.push(c),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

fn quoted(text: &str) -> Option<String> {
    let start = text.find(['\'', '"'])?;
    let quote = text[start..].chars().next()?;
    let rest = &text[start + 1..];
    let end = rest.find(quote)?;
    Some(rest[..end].to_string())
}

fn occurrences(text: &str, needle: &str) -> i64 {
    let mut count = 0i64;
    let mut rest = text;
    while let Some(position) = rest.find(needle) {
        count += 1;
        rest = &rest[position + needle.len()..];
    }
    count
}

fn references(text: &str, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let bytes = text.as_bytes();
    let mut from = 0usize;
    while let Some(position) = text[from..].find(name) {
        let start = from + position;
        let end = start + name.len();
        let before_ok = start == 0
            || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_' || bytes[start - 1] == b'$');
        let after_ok = end >= bytes.len()
            || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_' || bytes[end] == b'$');
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

fn identifier(part: &str) -> Option<String> {
    let name: String = part
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_framework_from_manifest() {
        let dir = std::env::temp_dir().join(format!("xfast-extract-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.json"), br#"{"dependencies": {"next": "14"}}"#).unwrap();
        let facts = repo_facts(&dir);
        assert!(facts
            .iter()
            .any(|(key, value)| *key == "repo.build.framework" && value == "next"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn counts_awaits_and_independence() {
        let text = "export async function f() {\n  const a = await one()\n  const b = await two(a)\n}\n";
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(count_awaits(&lines), 2);
        assert!(await_bindings(&lines).len() == 2);
        assert_eq!(memo_body(text).is_none(), true);
    }

    #[test]
    fn reads_usememo_body_and_deps() {
        let text = "const x = useMemo(() => user.a || user.b, [user.a, user.b])\n";
        let memo = memo_body(text).unwrap();
        assert_eq!(operator_count(&memo.body), 1);
        assert!(deps_primitive(&memo.deps));
    }

    #[test]
    fn spots_dynamic_nonliteral_import() {
        assert!(dynamic_nonliteral("const m = await import(`./frames/${name}.js`)\n"));
        assert!(!dynamic_nonliteral("const m = await import('./a')\n"));
    }

    #[test]
    fn splits_balanced_arguments() {
        assert_eq!(
            top_level_split("a, fn(b, c), d", ','),
            vec!["a".to_string(), "fn(b, c)".to_string(), "d".to_string()]
        );
    }

    #[test]
    fn import_type_and_next_defaults_are_classified() {
        let lines = vec![
            "import type { ListItem } from \".\";",
            "import { type Foo, Bar as Baz } from \"@headlessui/react\";",
        ];
        let entries = import_entries(&lines);
        assert_eq!(entries.len(), 2);
        assert!(entries[0].type_only);
        assert_eq!(entries[0].named_runtime, 0);
        assert!(!entries[1].type_only);
        assert_eq!(entries[1].named_runtime, 1);
        assert!(is_next_default_optimized("@headlessui/react"));
        assert!(is_next_default_optimized("lucide-react"));
        assert!(is_next_default_optimized("@heroicons/react/24/outline"));
        assert!(is_next_default_optimized("@heroicons/react"));
        assert!(!is_next_default_optimized("react-icons"));
        assert!(!is_next_default_optimized("@acme/barrel"));
    }

    #[test]
    fn type_only_multiline_import_is_skipped() {
        let lines = vec![
            "import type {",
            "  ListItem,",
            "  PathFilterItem,",
            "} from \".\";",
        ];
        let entries = import_entries(&lines);
        assert_eq!(entries.len(), 1);
        assert!(entries[0].type_only);
        assert_eq!(entries[0].named_runtime, 0);
        assert_eq!(entries[0].span, (1, 1));
    }

    #[test]
    fn type_declarations_are_not_expensive_work() {
        assert!(!is_work_line("type CartContextType = {"));
        assert!(!is_work_line("interface Props = {"));
        assert!(is_work_line("const rows = items.map((item) => item);"));
    }

    #[test]
    fn next_version_gates_default_optimize_packages() {
        assert_eq!(
            parse_next_version(r#"{"dependencies":{"next":"^15.6.0-canary.60"}}"#),
            Some((15, 6, 0))
        );
        assert_eq!(
            parse_next_version(r#"{"dependencies":{"next":"13.3.2-canary.13"}}"#),
            Some((13, 3, 2))
        );
        assert_eq!(
            parse_next_version(r#"{"dependencies":{"next":"latest"}}"#),
            None
        );
        assert_eq!(
            parse_next_version(r#"{"dependencies":{"next":"workspace:*"}}"#),
            None
        );
        assert!(next_version_has_defaults(Some((13, 5, 0))));
        assert!(next_version_has_defaults(Some((15, 6, 0))));
        assert!(!next_version_has_defaults(Some((13, 4, 19))));
        assert!(!next_version_has_defaults(Some((13, 3, 2))));
        assert!(!next_version_has_defaults(None));
    }

    #[test]
    fn route_analysis_isolates_handlers_and_requires_independent_prefix() {
        let dependent = [
            "export async function GET() {",
            "  const session = await auth()",
            "  const posts = await db.post.findMany({ where: { id: session.user.id } })",
            "  return Response.json(posts)",
            "}",
            "export async function POST(req: Request) {",
            "  const session = await auth()",
            "  if (!session) return new Response(null, { status: 401 })",
            "  const body = await req.json()",
            "  await db.post.create({ data: body })",
            "  return Response.json({})",
            "}",
        ];
        let analysis = analyze_route_file(&dependent);
        assert!(!analysis.parallelizable_prefix);
        assert_eq!(analysis.waterfall, 3);

        let independent = [
            "export async function GET() {",
            "  const session = await auth()",
            "  const config = await fetchConfig()",
            "  const data = await fetchReport(session.user.id)",
            "  return Response.json({ data, config })",
            "}",
        ];
        let analysis = analyze_route_file(&independent);
        assert!(analysis.parallelizable_prefix);
        assert_eq!(analysis.waterfall, 3);

        let guarded = [
            "export async function PATCH(req: Request) {",
            "  try {",
            "    if (!(await verify(req))) return new Response(null, { status: 403 })",
            "    const body = await req.json()",
            "    await db.update({ data: body })",
            "    return new Response(null, { status: 200 })",
            "  } catch {",
            "    return new Response(null, { status: 500 })",
            "  }",
            "}",
        ];
        assert!(!analyze_route_file(&guarded).parallelizable_prefix);
    }

    #[test]
    fn independence_requires_same_block_and_no_derived_dependency() {
        let independent =
            "export async function f() {\n  const a = await one()\n  const b = await two()\n}\n";
        let lines: Vec<&str> = independent.lines().collect();
        let result = await_independence(&lines, "a.ts", true, false);
        assert!(result.sequence_independent);
        assert!(!result.has_dependency);
        assert_eq!(result.spans.first(), Some(&(2, 13)));

        let derived = "export async function f() {\n  const page = await getPage()\n  const title = page.title\n  return await render({ title })\n}\n";
        let lines: Vec<&str> = derived.lines().collect();
        let result = await_independence(&lines, "a.ts", true, false);
        assert!(!result.sequence_independent);
        assert!(result.has_dependency);

        let cross_function = "async function a() {\n  const x = await one()\n}\nasync function b() {\n  const y = await two()\n}\n";
        let lines: Vec<&str> = cross_function.lines().collect();
        let result = await_independence(&lines, "a.ts", true, false);
        assert!(!result.sequence_independent);
        assert!(!result.has_dependency);
        assert!(result.review_span.is_none());
    }
}
