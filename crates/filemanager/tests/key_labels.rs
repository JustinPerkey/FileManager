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

const FORBIDDEN: [&str; 3] = [".shortcut(\"", "keys: vec![vec![\"", "keys: &[&[\""];

#[test]
fn views_take_key_labels_from_text() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut roots = vec![src.join("app").join("view")];
    if let Ok(tools) = fs::read_dir(src.join("tools")) {
        roots.extend(tools.flatten().map(|t| t.path().join("view")));
    }
    let mut files = Vec::new();
    for root in &roots {
        rs_files(root, &mut files);
    }
    assert!(!files.is_empty(), "no view files found");
    let mut found = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("a readable source file");
        for (i, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("#[cfg(test)]") {
                break;
            }
            if FORBIDDEN.iter().any(|f| line.contains(f)) {
                found.push(format!("{}:{}: {}", file.display(), i + 1, line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "inline key names:\n{}", found.join("\n"));
}
