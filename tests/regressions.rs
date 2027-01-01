//! 真实项目（vercel/commerce）精度缺陷回归：
//! 1) 构建产物目录（.next/node_modules/dist/build/target/out/.git/coverage）不进入扫描；
//! 2) 定位优先事实 span，缺失时显式 locatable:false（不再伪装 line 2）；
//! 3) parallel 只在证明无依赖时给 safe:true，不确定时降级 needs_review。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const IGNORED_DIRS: [&str; 8] = [
    ".next",
    "node_modules",
    "dist",
    "build",
    "target",
    "out",
    ".git",
    "coverage",
];

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("xfast-reg-{}-{}", std::process::id(), id));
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

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is not UTF-8")
}

fn fixture_input() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/realworld-commerce")
}

fn finding_chunks(json: &str) -> Vec<String> {
    let start = json.find("\"findings\":[").expect("findings key") + "\"findings\":[".len();
    let rest = &json[start..];
    let end = rest.find("],\"budgets\"").expect("findings array end");
    let body = &rest[..end];
    if body.is_empty() {
        return Vec::new();
    }
    body.split("{\"id\":\"F-")
        .skip(1)
        .map(|chunk| format!("{{\"id\":\"F-{chunk}"))
        .collect()
}

fn copy_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if IGNORED_DIRS.contains(&name.as_str()) {
                continue;
            }
            copy_tree(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

fn write_build_artifacts(root: &Path) {
    for dir in IGNORED_DIRS {
        if dir == ".git" {
            continue;
        }
        let path = root.join(dir).join("chunks/chunk.js");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            b"export async function chunk(){const a=await one();const b=await two();return [a,b]}\n",
        )
        .unwrap();
    }
    // .git 目录由单元测试（scan.rs）在临时树里覆盖；这里放一个最小占位文件。
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join(".git/HEAD"), b"ref: refs/heads/main\n").unwrap();
}

#[test]
fn ignored_build_dirs_do_not_change_findings_before_or_after_build() {
    let fixture = fixture_input();
    let output = run_in(std::env::temp_dir().as_path(), &[
        "analyze",
        fixture.to_str().unwrap(),
        "--extract",
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let baseline = stdout(&output);
    let chunks = finding_chunks(&baseline);
    assert_eq!(chunks.len(), 5, "{baseline}");
    for chunk in &chunks {
        for dir in IGNORED_DIRS {
            assert!(
                !chunk.contains(&format!("\"file\":\"{dir}/")),
                "finding leaked from ignored dir {dir}: {chunk}"
            );
        }
    }

    // 模拟构建前后：源码树先扫描一次，再写入全部构建产物目录后复扫，findings 应保持一致。
    let clean = TempDir::new();
    copy_tree(&fixture.join("input"), clean.path());
    let before = run_in(std::env::temp_dir().as_path(), &[
        "analyze",
        clean.path().to_str().unwrap(),
        "--extract",
        "--format",
        "json",
    ]);
    assert_eq!(before.status.code(), Some(0));
    let before_json = stdout(&before);

    write_build_artifacts(clean.path());
    let after = run_in(std::env::temp_dir().as_path(), &[
        "analyze",
        clean.path().to_str().unwrap(),
        "--extract",
        "--format",
        "json",
    ]);
    assert_eq!(after.status.code(), Some(0));
    let after_json = stdout(&after);

    assert_eq!(
        finding_chunks(&before_json).len(),
        finding_chunks(&after_json).len(),
        "build artifacts changed findings count"
    );
    assert_eq!(before_json, after_json, "build artifacts changed report");
}

#[test]
fn commerce_patterns_have_real_locations_and_no_unsafe_parallel() {
    let fixture = fixture_input();
    let output = run_in(std::env::temp_dir().as_path(), &[
        "analyze",
        fixture.to_str().unwrap(),
        "--extract",
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let json = stdout(&output);
    let chunks = finding_chunks(&json);
    assert_eq!(chunks.len(), 5, "{json}");

    let find = |file: &str| {
        chunks
            .iter()
            .find(|chunk| chunk.contains(&format!("\"file\":\"{file}\"")))
            .unwrap_or_else(|| panic!("missing finding for {file}: {json}"))
    };

    // 真实 commerce 依赖链（page -> title -> OpengraphImage）与搜索页派生依赖：不得再报 parallel。
    assert!(!json.contains("\"file\":\"app/[page]/opengraph-image.tsx\""), "{json}");
    assert!(!json.contains("\"rule\":\"react.async.parallel\",\"severity\":\"critical\",\"impact_source\":\"vercel-react-best-practices#async-parallel#CRITICAL\",\"confidence\":1,\"location\":{\"file\":\"app/search/page.tsx\""), "{json}");
    assert!(!json.contains("\"file\":\"lib/dependent.ts\""), "{json}");

    let independent = find("lib/independent.ts");
    assert!(independent.contains("\"rule\":\"react.async.parallel\""), "{independent}");
    assert!(
        independent.contains("\"location\":{\"file\":\"lib/independent.ts\",\"line\":4,\"column\":16}"),
        "{independent}"
    );
    assert!(independent.contains("\"safe\":true"), "{independent}");
    assert!(!independent.contains("needs_review"), "{independent}");

    // 证据不足（中间语句引用但不直接流入 await）→ needs_review、advisory、无 safe patch。
    let ambiguous = find("lib/ambiguous.ts");
    assert!(ambiguous.contains("\"rule\":\"react.async.parallel\""), "{ambiguous}");
    assert!(ambiguous.contains("\"review\":\"needs_review\""), "{ambiguous}");
    assert!(ambiguous.contains("\"advisory\":true"), "{ambiguous}");
    assert!(ambiguous.contains("\"patch\":null"), "{ambiguous}");
    assert!(!ambiguous.contains("\"safe\":true"), "{ambiguous}");
    assert!(
        ambiguous.contains("\"line\":4,\"column\":17"),
        "{ambiguous}"
    );

    // @headlessui/react 已在 Next 15 默认 optimizePackageImports 列表：不得报 critical。
    assert!(
        !json.contains("\"file\":\"components/cart/cart-dialog.tsx\""),
        "Next default optimized package must not be reported: {json}"
    );
    // 同列表的 lucide-react / @heroicons/react 同样排除。
    assert!(
        !json.contains("\"file\":\"lib/known-default-barrel.ts\""),
        "Next default optimized packages must not be reported: {json}"
    );
    // `import type` 在运行时零字节：类型导入不构成 barrel 运行时 finding。
    assert!(
        !json.contains("\"file\":\"components/layout/search/filter/dropdown.tsx\""),
        "type-only import must not be reported: {json}"
    );
    // 同目录 loading.tsx 已是该段 page 的 Suspense 边界（但不算 layout 的边界）。
    assert!(
        !json.contains("\"file\":\"app/dashboard/page.tsx\""),
        "page with sibling loading.tsx must not be reported: {json}"
    );
    // 注释里的 "await" 不算真实 await；非 JSX 的 return ( 不算组件；跨函数作用域不构成 defer；
    // `type X = {` 不算昂贵渲染工作。
    for file in [
        "app/layout.tsx",
        "lib/shopify-fetch.ts",
        "lib/await-scope.ts",
        "components/cart/cart-context.tsx",
    ] {
        assert!(
            !json.contains(&format!("\"file\":\"{file}\"")),
            "false-positive extraction pattern must not be reported: {file}: {json}"
        );
    }

    // 本地 barrel 的运行时命名导入仍是可执行 critical，并定位真实 import 行。
    let local_barrel = find("components/legacy-barrel/consumer.ts");
    assert!(local_barrel.contains("\"rule\":\"react.bundle.barrel_imports\""), "{local_barrel}");
    assert!(local_barrel.contains("\"severity\":\"critical\""), "{local_barrel}");
    assert!(
        local_barrel.contains("\"location\":{\"file\":\"components/legacy-barrel/consumer.ts\",\"line\":1,\"column\":1}"),
        "{local_barrel}"
    );
    assert!(!local_barrel.contains("needs_review"), "{local_barrel}");

    // 第三方 barrel 包在 Next 下无法确定是否被默认优化 → needs_review，而非 critical。
    let unknown_barrel = find("lib/unknown-barrel.ts");
    assert!(unknown_barrel.contains("\"rule\":\"react.bundle.barrel_imports\""), "{unknown_barrel}");
    assert!(unknown_barrel.contains("\"severity\":\"medium\""), "{unknown_barrel}");
    assert!(unknown_barrel.contains("\"review\":\"needs_review\""), "{unknown_barrel}");
    assert!(unknown_barrel.contains("\"advisory\":true"), "{unknown_barrel}");
    assert!(unknown_barrel.contains("\"patch\":null"), "{unknown_barrel}");
    assert!(
        unknown_barrel.contains("\"location\":{\"file\":\"lib/unknown-barrel.ts\",\"line\":1,\"column\":1}"),
        "{unknown_barrel}"
    );

    let suspense = find("app/search/page.tsx");
    assert!(suspense.contains("\"rule\":\"react.async.suspense_boundaries\""), "{suspense}");
    assert!(
        suspense.contains("\"location\":{\"file\":\"app/search/page.tsx\",\"line\":11,\"column\":16}"),
        "{suspense}"
    );
}

#[test]
fn locations_prefer_fact_spans_and_mark_unlocatable_explicitly() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("app")).unwrap();
    let source = "export async function f() {\n  const a = await one()\n  const b = await two()\n  const c = a + b\n  return c\n}\n";
    fs::write(dir.path().join("app/page.tsx"), source).unwrap();
    let facts = "*\trepo.build.framework\tnext\napp/page.tsx\tjs.async.await_count\t2\napp/page.tsx\tjs.await.sequence_independent\ttrue\napp/page.tsx\tjs.await.has_dependency\tfalse\n";
    fs::write(dir.path().join("facts.tsv"), facts).unwrap();

    // 无事实 span、无锚点：显式不可定位，绝不伪装 line 2。
    let json_out = run_in(dir.path(), &["analyze", ".", "--format", "json"]);
    assert_eq!(json_out.status.code(), Some(0));
    let json = stdout(&json_out);
    assert!(json.contains("\"line\":null,\"column\":null,\"locatable\":false"), "{json}");
    assert!(!json.contains("\"line\":2,"), "{json}");
    let yaml_out = run_in(dir.path(), &["analyze", "."]);
    let yaml = stdout(&yaml_out);
    assert!(yaml.contains("      line: null\n      column: null\n      locatable: false\n"), "{yaml}");

    // 锚点仍按旧口径定位（fixture 黄金兼容）：锚点行 + 1。
    let anchored = format!("// xfast-expect: react.async.parallel\n{source}");
    fs::write(dir.path().join("app/page.tsx"), anchored).unwrap();
    let anchored_out = run_in(dir.path(), &["analyze", ".", "--format", "json"]);
    let anchored_json = stdout(&anchored_out);
    assert!(anchored_json.contains("\"line\":2,"), "{anchored_json}");

    // 事实自带 span 优先于锚点注释：直接采用 facts.tsv 第 4/5 列。
    let spanned = "*\trepo.build.framework\tnext\napp/page.tsx\tjs.async.await_count\t2\t4\t1\napp/page.tsx\tjs.await.sequence_independent\ttrue\t5\t3\napp/page.tsx\tjs.await.has_dependency\tfalse\n";
    fs::write(dir.path().join("facts.tsv"), spanned).unwrap();
    let spanned_out = run_in(dir.path(), &["analyze", ".", "--format", "json"]);
    let spanned_json = stdout(&spanned_out);
    assert!(
        spanned_json.contains("\"location\":{\"file\":\"app/page.tsx\",\"line\":5,\"column\":3}"),
        "{spanned_json}"
    );
}

#[test]
fn taxonomy_patterns_version_gated_loading_boundary_and_handler_isolation() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/realworld-taxonomy");
    let output = run_in(std::env::temp_dir().as_path(), &[
        "analyze",
        fixture.to_str().unwrap(),
        "--extract",
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let json = stdout(&output);
    let chunks = finding_chunks(&json);
    assert_eq!(chunks.len(), 3, "{json}");
    let find = |file: &str| {
        chunks
            .iter()
            .find(|chunk| chunk.contains(&format!("\"file\":\"{file}\"")))
            .unwrap_or_else(|| panic!("missing finding for {file}: {json}"))
    };

    // 同目录 loading.tsx 已覆盖 page 的 Suspense 边界 → 不报。
    assert!(
        !json.contains("\"file\":\"app/dashboard/page.tsx\""),
        "page with sibling loading.tsx must not be reported: {json}"
    );
    // loading.tsx 不覆盖同层 layout → layout 仍报 high。
    let layout = find("app/dashboard/layout.tsx");
    assert!(layout.contains("\"rule\":\"react.async.suspense_boundaries\""), "{layout}");
    assert!(layout.contains("\"severity\":\"high\""), "{layout}");

    // Next 13.3.2 < 13.5：默认优化列表不生效 → barrel 降级 needs_review，不报 critical。
    let barrel = find("components/icons.tsx");
    assert!(barrel.contains("\"rule\":\"react.bundle.barrel_imports\""), "{barrel}");
    assert!(barrel.contains("\"severity\":\"medium\""), "{barrel}");
    assert!(barrel.contains("\"review\":\"needs_review\""), "{barrel}");
    assert!(barrel.contains("next version unknown or <13.5"), "{barrel}");
    assert!(barrel.contains("\"patch\":null"), "{barrel}");

    // 不同 handler 的 await 不合并；依赖链不报 api_routes。
    assert!(
        !json.contains("\"file\":\"app/api/report/route.ts\""),
        "dependent GET route must not be reported: {json}"
    );
    assert!(
        !json.contains("\"file\":\"app/api/posts/route.ts\""),
        "GET/POST must be analyzed per handler, not merged: {json}"
    );
    // 同 handler 内独立前缀仍能被证明并给出 critical + safe:true。
    let independent = find("app/api/independent/route.ts");
    assert!(independent.contains("\"rule\":\"react.async.api_routes\""), "{independent}");
    assert!(independent.contains("\"severity\":\"critical\""), "{independent}");
    assert!(independent.contains("\"safe\":true"), "{independent}");
}
