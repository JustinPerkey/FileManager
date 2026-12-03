//! Views take every key name from a `text.rs` constant: no key-cap label is
//! written as a string literal in a view file.

use std::fs;
use std::path::{Path, PathBuf};

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs")
            && path.file_name().is_some_and(|n| n != "tests.rs")
        {
            out.push(path);
        }
    }
}

/// Forbidden forms, written without whitespace.
const FORBIDDEN: [&str; 5] = [
    ".shortcut(\"",
    ".shortcut(format!(",
    ".shortcut(SharedString::from(\"",
    "keys:vec![vec![\"",
    "keys:&[&[\"",
];

/// 1-based line numbers where a forbidden form starts, in the text before the
/// first `#[cfg(test)]` line. Whitespace is ignored, so wrapped calls match.
fn inline_key_names(source: &str) -> Vec<usize> {
    let mut compact = String::new();
    let mut lines = Vec::new(); // line of each byte of `compact`
    for (i, line) in source.lines().enumerate() {
        if line.trim_start().starts_with("#[cfg(test)]") {
            break;
        }
        for c in line.chars().filter(|c| !c.is_whitespace()) {
            compact.push(c);
            lines.extend(std::iter::repeat_n(i + 1, c.len_utf8()));
        }
    }
    let mut found = Vec::new();
    for form in FORBIDDEN {
        for (at, _) in compact.match_indices(form) {
            found.push(lines[at]);
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

#[test]
fn views_take_key_labels_from_text() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src = manifest.join("src");
    let mut view_roots = vec![src.join("app").join("view")];
    if let Ok(tools) = fs::read_dir(src.join("tools")) {
        view_roots.extend(
            tools
                .flatten()
                .map(|t| t.path())
                .filter(|p| p.is_dir())
                .map(|p| p.join("view")),
        );
    }
    let widgets = manifest.join("../fm-ui/src/widgets");
    let mut files = Vec::new();
    for root in view_roots.iter().chain(std::iter::once(&widgets)) {
        let mut in_root = Vec::new();
        rs_files(root, &mut in_root);
        assert!(!in_root.is_empty(), "no files found in {}", root.display());
        files.extend(in_root);
    }
    let mut found = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("a readable source file");
        for line in inline_key_names(&text) {
            found.push(format!("{}:{line}", file.display()));
        }
    }
    assert!(found.is_empty(), "inline key names:\n{}", found.join("\n"));
}

#[test]
fn wrapped_forms_are_found() {
    assert_eq!(inline_key_names("a\n.shortcut(\n    \"Ctrl+O\",\n)\n"), [2]);
    assert_eq!(inline_key_names("x\ny\n.shortcut(format!(\"{}\", k))"), [3]);
    assert_eq!(
        inline_key_names("a\nb\nkeys: &[\n &[\"Ctrl\", \"O\"]]"),
        [3]
    );
}

#[test]
fn correct_code_is_not_flagged() {
    let none: Vec<usize> = Vec::new();
    assert_eq!(
        inline_key_names(".shortcut(fm_ui::text::key_hint(text::OPEN_KEYS))"),
        none
    );
    assert_eq!(
        inline_key_names(".shortcut(\n    fm_ui::text::key_hint(\n text::OPEN_KEYS,\n    ),\n)"),
        none
    );
}

#[test]
fn test_modules_are_skipped() {
    let none: Vec<usize> = Vec::new();
    assert_eq!(
        inline_key_names("fn a() {}\n#[cfg(test)]\nmod t { x.shortcut(\"Ctrl+O\"); }"),
        none
    );
}
