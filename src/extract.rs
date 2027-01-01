//! 最小 TSX/TS 事实抽取器（**heuristic / partial**）。
//!
//! 只用文本与括号平衡做结构化推断，没有 AST，也没有类型信息：
//! 覆盖 facts-v0 45 条里与「结构可判定」相关的 26 条，其余按 facts-v0 §2
//! 缺省列落值。因此 `--extract` 的结论必须视为**近似**，不能替代
//! `--facts` 的事实向量；实测覆盖与偏离见 REPORT.md §4。

use std::fs;
use std::path::{Path, PathBuf};

const SOURCE_EXT: [&str; 6] = ["ts", "tsx", "js", "jsx", "mjs", "cjs"];
const SKIP_DIRS: [&str; 5] = [".git", "node_modules", "target", "dist", "build"];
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

pub struct Extracted {
    pub facts: String,
    pub files: usize,
    pub keys: usize,
}

pub fn extract(root: &Path) -> Extracted {
    let mut rows: Vec<(String, &'static str, String)> = Vec::new();
    for (key, value) in repo_facts(root) {
        rows.push(("*".to_string(), key, value));
    }

    let mut sources: Vec<(String, PathBuf)> = Vec::new();
    walk(root, root, &mut sources);
    sources.sort_by(|a, b| a.0.cmp(&b.0));

    let mut keys = 0usize;
    for (relative, path) in &sources {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(_) => continue,
        };
        let facts = file_facts(root, relative, &text);
        keys += facts.len();
        for (key, value) in facts {
            rows.push((relative.clone(), key, value));
        }
    }

    let mut facts = String::from("# extracted by xfast --extract (heuristic/partial; not a fact vector)\n");
    for (file, key, value) in &rows {
        facts.push_str(file);
        facts.push('\t');
        facts.push_str(key);
        facts.push('\t');
        facts.push_str(value);
        facts.push('\n');
    }
    Extracted { facts, files: sources.len(), keys }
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

fn file_facts(root: &Path, file: &str, text: &str) -> Vec<(&'static str, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let mut push = |key: &'static str, value: String| out.push((key, value));

    let awaits = await_bindings(&lines);
    let await_count = count_awaits(&lines);
    let in_loop = await_in_loop(&lines);
    // F09：后一个 await 的实参引用**任一**更早的 await 绑定即视为有依赖（保守）。
    let has_dependency = awaits.iter().enumerate().any(|(index, (line, _))| {
        awaits[..index]
            .iter()
            .flat_map(|(_, names)| names.iter())
            .any(|name| references(lines[*line], name))
    });

    push("js.async.await_count", await_count.to_string());
    push("js.await.in_loop", in_loop.to_string());
    push("js.await.has_dependency", has_dependency.to_string());
    push(
        "js.await.sequence_independent",
        (await_count >= 2 && !has_dependency).to_string(),
    );
    push("js.await.same_try_block", (await_count >= 2 && text.contains("try {")).to_string());

    let independent_prefix = awaits.iter().enumerate().any(|(index, (line, _))| {
        let earlier: Vec<&String> = awaits[..index].iter().flat_map(|(_, names)| names.iter()).collect();
        !earlier.iter().any(|name| references(lines[*line], name))
    });
    push(
        "js.await.parallelizable_prefix",
        (await_count >= 3 && independent_prefix && !in_loop).to_string(),
    );
    // 近似：把「串行 await 条数」当作瀑布链长（facts-v0 F21 的绑定引用链在此按条数取上界）。
    push("js.await.waterfall_chain_length", await_count.to_string());

    if let Some((index, args)) = promise_all(&lines) {
        push("js.await.promise_all_arg_count", args.to_string());
        let destructured = destructured_names(&lines[index]);
        let tails: Vec<usize> = awaits
            .iter()
            .filter(|(line, _)| *line > index)
            .map(|(line, _)| *line)
            .filter(|line| !destructured.iter().any(|name| references(lines[*line], name)))
            .collect();
        push("js.await.independent_tail_count", tails.len().to_string());
        push("js.await.promise_all_then_independent", (!tails.is_empty()).to_string());
    }
    push(
        "js.await.uses_better_all",
        (text.contains("better-all") || prestarted_promise(&lines, &awaits)).to_string(),
    );

    let (order, cheap, independent) = flag_guard(&lines, &awaits);
    push("js.await.flag_guard_order", order.to_string());
    push("js.await.flag_guard_cheap_operand", cheap.to_string());
    push(
        "js.await.flag_guard_operand_independent",
        independent.to_string(),
    );

    let (branch_uses, guard_before_use) = defer_candidate(&lines, &awaits);
    push("js.await.binding_branch_use_count", branch_uses.to_string());
    push("js.await.guard_before_use", guard_before_use.to_string());

    push("react.route.handler", route_handler(file, text).to_string());
    push("react.file.is_root_layout", is_root_layout(file).to_string());
    push(
        "react.component.async_server",
        (is_async_component(text) && !text.contains("'use client'")).to_string(),
    );
    push("react.component.awaits_before_jsx", awaits_before_jsx(&lines).to_string());
    push(
        "react.jsx.suspense_boundary_in_file",
        text.contains("<Suspense").to_string(),
    );

    let imports = imports(&lines);
    let barrel = imports.iter().find(|source| is_barrel(root, file, source));
    if let Some(source) = barrel {
        push("js.import.barrel_package", "true".to_string());
        push(
            "react.import.named_from_barrel_count",
            named_imports(&lines, source).to_string(),
        );
    }
    push(
        "react.import.heavy_static",
        imports.iter().any(|source| is_heavy(source)).to_string(),
    );
    push(
        "react.import.third_party_noncritical",
        imports.iter().any(|source| is_noncritical(source)).to_string(),
    );
    push(
        "react.import.dynamic_wrapped",
        (text.contains("dynamic(") || text.contains("lazy(") || text.contains("import(")).to_string(),
    );
    push(
        "react.import.dynamic_nonliteral",
        dynamic_nonliteral(text).to_string(),
    );
    push(
        "react.import.dynamic_literal_map",
        literal_loader_map(&lines).to_string(),
    );
    push(
        "react.fs.path_variable_segment",
        variable_path_segment(text).to_string(),
    );

    push("react.component.memoized", (text.contains("= memo(")
        || text.contains("memo(function")
        || text.contains("React.memo("))
        .to_string());
    match memo_body(text) {
        Some(memo) => {
            let operators = operator_count(&memo.body);
            let calls = memo.body.contains('(') || memo.body.contains("new ");
            push("react.hook.usememo", "true".to_string());
            push("react.hook.body_operator_count", operators.to_string());
            push(
                "react.hook.body_primitive_result",
                (operators >= 1 && !calls && !memo.body.contains('{')).to_string(),
            );
            push("react.hook.deps_primitive", deps_primitive(&memo.deps).to_string());
            push("react.hook.body_calls_function", calls.to_string());
        }
        None => push("react.hook.usememo", "false".to_string()),
    }

    let (expensive, work_in_usememo, render_cost) = rerender_signals(&lines);
    push("react.component.expensive_before_early_return", expensive.to_string());
    push("react.component.work_in_usememo", work_in_usememo.to_string());
    push("react.component.render_cost", render_cost.to_string());

    out
}

// ---------------------------------------------------------------- await facts

fn count_awaits(lines: &[&str]) -> i64 {
    lines
        .iter()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| occurrences(line, "await "))
        .sum::<i64>()
        + lines
            .iter()
            .filter(|line| !line.trim_start().starts_with("//"))
            .map(|line| occurrences(line, "await("))
            .sum::<i64>()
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

fn await_in_loop(lines: &[&str]) -> bool {
    let mut loops: Vec<usize> = Vec::new();
    let mut depth = 0usize;
    for line in lines {
        let trimmed = line.trim_start();
        let opens_loop = (trimmed.contains("for (")
            || trimmed.contains("for await")
            || trimmed.contains("while (")
            || trimmed.contains("do {"))
            && trimmed.contains('{');
        if !loops.is_empty() && trimmed.contains("await ") {
            return true;
        }
        depth += occurrences(line, "{") as usize;
        if opens_loop {
            loops.push(depth);
        }
        let closes = occurrences(line, "}") as usize;
        for _ in 0..closes {
            depth = depth.saturating_sub(1);
            if loops.last() == Some(&(depth + 1)) {
                loops.pop();
            }
        }
    }
    false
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

fn defer_candidate(lines: &[&str], awaits: &[(usize, Vec<String>)]) -> (i64, bool) {
    for (line, names) in awaits {
        let uses: Vec<usize> = lines
            .iter()
            .enumerate()
            .skip(line + 1)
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

fn route_handler(file: &str, text: &str) -> bool {
    let is_route = file.ends_with("/route.ts")
        || file.ends_with("/route.js")
        || file.ends_with("/route.tsx");
    if !is_route {
        return text.contains("'use server'");
    }
    text.contains("export async function GET") || text.contains("export function GET")
}

fn is_root_layout(file: &str) -> bool {
    file.ends_with("app/layout.tsx")
        || file.ends_with("app/layout.jsx")
        || file.ends_with("app/layout.ts")
        || file.ends_with("pages/_app.tsx")
        || file.ends_with("pages/_app.jsx")
}

fn is_async_component(text: &str) -> bool {
    text.contains("async function") && (text.contains("return <") || text.contains("return ("))
}

fn awaits_before_jsx(lines: &[&str]) -> bool {
    let first_await = lines.iter().position(|line| line.contains("await "));
    let first_jsx = lines
        .iter()
        .position(|line| line.contains("return <") || line.contains("return ("));
    match (first_await, first_jsx) {
        (Some(await_line), Some(jsx)) => await_line < jsx,
        _ => false,
    }
}

fn imports(lines: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if !trimmed.starts_with("import ") {
            continue;
        }
        if let Some((_, rest)) = trimmed.split_once("from ") {
            if let Some(source) = quoted(rest) {
                out.push(source);
            }
        } else if let Some(start) = trimmed.find("import \"") {
            if let Some(source) = quoted(&trimmed[start + "import ".len()..]) {
                out.push(source);
            }
        }
    }
    out
}

fn is_barrel(root: &Path, file: &str, source: &str) -> bool {
    if BARREL_PACKAGES.contains(&source) {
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

fn named_imports(lines: &[&str], source: &str) -> i64 {
    for line in lines {
        let trimmed = line.trim();
        if !trimmed.starts_with("import ") || !trimmed.contains(source) {
            continue;
        }
        if let (Some(open), Some(close)) = (trimmed.find('{'), trimmed.find('}')) {
            if close > open {
                return top_level_split(&trimmed[open + 1..close], ',').len() as i64;
            }
        }
    }
    0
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
    if trimmed.starts_with("//") || trimmed.starts_with("return") {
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
                if !SKIP_DIRS.contains(&name.as_str()) {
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
}
