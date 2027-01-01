//! `xfast licenses`：离线打印内嵌的 6 份声明（5 份 MIT 全文 + PSF 占位）。

use std::io::Write;

use crate::report::{CORPUS, CORPUS_LOCK_ID, TOOL_VERSION};

struct MitDeclaration {
    repository: &'static str,
    skills: &'static str,
    commit: &'static str,
    file: &'static str,
    sha256: &'static str,
    body: &'static str,
}

const MIT_DECLARATIONS: [MitDeclaration; 5] = [
    MitDeclaration {
        repository: "addyosmani/agent-skills",
        skills: "performance-optimization",
        commit: "7676817c12a1317454ae3898a0c5c1eacf5dd3d5",
        file: "corpus/licenses/MIT-ADDY-2025.txt",
        sha256: "6f202f8bd568cd730dbb2b0d1f8e243bc74c2fa1f64dbce9b2c7ea08bd5c9fd7",
        body: include_str!("assets/licenses/MIT-ADDY-2025.txt"),
    },
    MitDeclaration {
        repository: "addyosmani/web-quality-skills",
        skills: "performance, core-web-vitals",
        commit: "95d6e255",
        file: "corpus/licenses/MIT-ADDY-2026.txt",
        sha256: "c122223ac43e86421958e18623979942c21b642951e2e3736dcb63eff13587c3",
        body: include_str!("assets/licenses/MIT-ADDY-2026.txt"),
    },
    MitDeclaration {
        repository: "vercel-labs/agent-skills",
        skills: "vercel-react-best-practices, vercel-react-native-skills",
        commit: "7c180d9044c9ae2b442b567aad4e42a28dd5ed62",
        file: "corpus/licenses/MIT-VERCEL.txt",
        sha256: "7c40e41e775e80e3f7375443354d689cf0d8220e02aac3ae3a27db4a994302dc",
        body: include_str!("assets/licenses/MIT-VERCEL.txt"),
    },
    MitDeclaration {
        repository: "twostraws/SwiftUI-Agent-Skill",
        skills: "swiftui-pro",
        commit: "be297ff8",
        file: "corpus/licenses/MIT-PAUL-HUDSON.txt",
        sha256: "b9b479e6df9f27cbc8e7abe91f771b396f3f0fa114d070c7c0b02c820c6b74dc",
        body: include_str!("assets/licenses/MIT-PAUL-HUDSON.txt"),
    },
    MitDeclaration {
        repository: "wshobson/agents",
        skills: "python-performance-optimization",
        commit: "c4b82b0a",
        file: "corpus/licenses/MIT-SETH-HOBSON.txt",
        sha256: "25ee5b10745b5772693ec03702d85b7eadfd2feed5acbd677a267d1a600f6aaa",
        body: include_str!("assets/licenses/MIT-SETH-HOBSON.txt"),
    },
];

const PSF_SHA256: &str = "a18529817bf398e0b151f69efb3d078d3fa56178fadf1800dc9a1f436074f567";
const PSF_FILE: &str = "corpus/licenses/PSF-2.0.txt";
const PSF_BODY: &str = include_str!("assets/licenses/PSF-2.0.txt");

pub fn text() -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "xfast {TOOL_VERSION} (capacity: contract-preview) \u{2014} bundled third-party licenses\n"
    ));
    out.push_str(&format!("corpus: {CORPUS}\n"));
    out.push_str(&format!("corpus lock_id: {CORPUS_LOCK_ID}\n"));
    out.push_str("declarations: 6 (5 MIT full texts + 1 PSF placeholder), embedded at build time\n");
    out.push_str("notice: Third-Party Notices are also shipped as THIRD-PARTY-NOTICES.md;\n");
    out.push_str("        the texts below come from corpus/licenses/ and are the ones this binary ships.\n");
    out.push('\n');

    for (index, declaration) in MIT_DECLARATIONS.iter().enumerate() {
        out.push_str(&format!(
            "## {}/6 MIT \u{2014} {}\n",
            index + 1,
            declaration.repository
        ));
        out.push_str(&format!("skills: {}\n", declaration.skills));
        out.push_str(&format!("commit: {}\n", declaration.commit));
        out.push_str(&format!("file: {}\n", declaration.file));
        out.push_str(&format!("sha256: {}\n", declaration.sha256));
        out.push('\n');
        out.push_str(declaration.body.trim_end_matches('\n'));
        out.push_str("\n\n");
    }

    out.push_str("## 6/6 PSF-2.0 \u{2014} placeholder (standard variant only)\n");
    out.push_str(&format!("file: {PSF_FILE}\n"));
    out.push_str(&format!("sha256: {PSF_SHA256}\n"));
    out.push_str("scope: this is a placeholder, not the license text.\n");
    out.push_str("       The slim variant does not bundle CPython/libpython, so the PSF-2.0\n");
    out.push_str("       redistribution obligation is not triggered by this artifact. The standard\n");
    out.push_str("       variant (beta.2 and later) replaces it with the full PSF LICENSE text plus\n");
    out.push_str("       the CPython LICENSE summary. `licenses` always prints 6 declarations.\n");
    out.push_str("note: the quoted file below was pinned in the corpus manifest for v0.8.0-beta.0\n");
    out.push_str("      and is reused unchanged (same sha256, no edits).\n");
    out.push('\n');
    out.push_str(PSF_BODY.trim_end_matches('\n'));
    out.push('\n');

    out
}

pub fn print() {
    let mut stdout = std::io::stdout();
    let _ = stdout.write_all(text().as_bytes());
    let _ = stdout.flush();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sha256;

    fn digest_hex(text: &str) -> String {
        sha256::hex(&sha256::digest(text.as_bytes()))
    }

    #[test]
    fn embedded_mit_texts_match_declared_digests() {
        for declaration in MIT_DECLARATIONS.iter() {
            assert_eq!(digest_hex(declaration.body), declaration.sha256);
        }
    }

    #[test]
    fn embedded_psf_text_matches_declared_digest() {
        assert_eq!(digest_hex(PSF_BODY), PSF_SHA256);
    }

    #[test]
    fn output_has_six_declarations() {
        let output = text();
        let sections = output.lines().filter(|line| line.starts_with("## ")).count();
        assert_eq!(sections, 6);
        assert_eq!(MIT_DECLARATIONS.len(), 5);
        assert!(output.contains("## 6/6 PSF-2.0"));
        assert!(output.contains("declarations: 6 (5 MIT full texts + 1 PSF placeholder)"));
    }

    #[test]
    fn output_is_offline_static_text() {
        let output = text();
        assert!(!output.contains("http://"));
        assert!(!output.contains("https://"));
    }
}
