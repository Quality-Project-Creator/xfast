//! 输入指纹：对扫描根下文件按相对路径排序后做 SHA-256，作为 `run.id` 的唯一来源。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::sha256::Sha256;

/// 扫描与抽取统一忽略的构建/依赖目录（确定性固定集合）。
pub const IGNORED_DIRS: [&str; 8] = [
    ".next",
    "node_modules",
    "dist",
    "build",
    "target",
    "out",
    ".git",
    "coverage",
];

pub fn digest(root: &Path) -> io::Result<[u8; 32]> {
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    walk(root, root, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut hasher = Sha256::new();
    for (relative, path) in files {
        let data = fs::read(&path)?;
        hasher.update(relative.as_bytes());
        hasher.update(&[0u8]);
        hasher.update(&(data.len() as u64).to_le_bytes());
        hasher.update(&data);
    }
    Ok(hasher.finalize())
}

fn walk(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if IGNORED_DIRS.contains(&name.as_ref()) {
                continue;
            }
            walk(root, &path, files)?;
        } else if file_type.is_file() {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            files.push((to_slash(relative), path));
        }
        // 符号链接不跟随，避免环与外部路径泄漏。
    }
    Ok(())
}

fn to_slash(path: &Path) -> String {
    path.components()
        .filter_map(|component| match component {
            std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            std::path::Component::ParentDir => Some("..".to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TempTree(PathBuf);

    impl TempTree {
        fn new() -> Self {
            let id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "xfast-scan-{}-{}",
                std::process::id(),
                id
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn digest_is_stable_and_content_sensitive() {
        let tree = TempTree::new();
        fs::create_dir_all(tree.0.join("src")).unwrap();
        fs::write(tree.0.join("src/a.ts"), b"export const a = 1;\n").unwrap();
        fs::write(tree.0.join("b.ts"), b"export const b = 2;\n").unwrap();

        let first = digest(&tree.0).unwrap();
        let second = digest(&tree.0).unwrap();
        assert_eq!(first, second);

        fs::write(tree.0.join("b.ts"), b"export const b = 3;\n").unwrap();
        assert_ne!(first, digest(&tree.0).unwrap());
    }

    #[test]
    fn digest_ignores_path_text_of_root() {
        let first = TempTree::new();
        let second = TempTree::new();
        fs::write(first.0.join("x"), b"same").unwrap();
        fs::write(second.0.join("x"), b"same").unwrap();
        assert_eq!(digest(&first.0).unwrap(), digest(&second.0).unwrap());
    }

    #[test]
    fn digest_ignores_all_build_artifact_directories() {
        let clean = TempTree::new();
        fs::create_dir_all(clean.0.join("src")).unwrap();
        fs::write(clean.0.join("src/a.ts"), b"export const a = 1;\n").unwrap();
        let built = TempTree::new();
        fs::create_dir_all(built.0.join("src")).unwrap();
        fs::write(built.0.join("src/a.ts"), b"export const a = 1;\n").unwrap();
        for dir in IGNORED_DIRS {
            let artifact = built.0.join(dir).join("chunk.js");
            fs::create_dir_all(artifact.parent().unwrap()).unwrap();
            fs::write(&artifact, b"const x = await one(); const y = await two();\n").unwrap();
        }
        assert_eq!(digest(&clean.0).unwrap(), digest(&built.0).unwrap());
    }
}
