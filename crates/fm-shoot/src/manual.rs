//! The manual's image check behind `filemanager-shoot --check-manual <dir>`:
//! the manual references at least one image, every referenced image has a
//! scenario that makes it, and no committed PNG is unreferenced.

use std::collections::BTreeSet;
use std::path::Path;

/// The stems of every `images/<name>.png` the manual references.
#[must_use]
pub fn referenced_images(manual: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = manual;
    while let Some(at) = rest.find("images/") {
        rest = &rest[at + "images/".len()..];
        let stem: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if rest[stem.len()..].starts_with(".png") {
            found.insert(stem);
        }
    }
    found
}

/// What is wrong, one sentence each; empty when the manual and its images agree.
#[must_use]
pub fn problems(manual: &str, pngs: &BTreeSet<String>, scenarios: &[&str]) -> Vec<String> {
    let images = referenced_images(manual);
    let mut found = Vec::new();
    if images.is_empty() {
        found.push("the manual references no images".to_owned());
    }
    let missing: Vec<&String> = images
        .iter()
        .filter(|n| !scenarios.contains(&n.as_str()))
        .collect();
    if !missing.is_empty() {
        found.push(format!("manual images without a scenario: {missing:?}"));
    }
    let orphans: Vec<&String> = pngs.iter().filter(|s| !images.contains(*s)).collect();
    if !orphans.is_empty() {
        found.push(format!("images the manual does not use: {orphans:?}"));
    }
    found
}

/// Checks `<dir>/user-manual.md` against the `*.png` files of `<dir>/images/`.
///
/// # Errors
/// The manual or the image folder cannot be read; the message names the path.
pub fn check_dir(dir: &Path, scenarios: &[&str]) -> Result<Vec<String>, String> {
    let manual_path = dir.join("user-manual.md");
    let manual = std::fs::read_to_string(&manual_path)
        .map_err(|e| format!("cannot read {}: {e}", manual_path.display()))?;
    let images = dir.join("images");
    let read_err = |e: std::io::Error| format!("cannot read {}: {e}", images.display());
    let mut pngs = BTreeSet::new();
    for entry in std::fs::read_dir(&images).map_err(read_err)? {
        let path = entry.map_err(read_err)?.path();
        if path.extension().is_some_and(|x| x == "png") {
            if let Some(stem) = path.file_stem() {
                pngs.insert(stem.to_string_lossy().into_owned());
            }
        }
    }
    Ok(problems(&manual, &pngs, scenarios))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn referenced_images_finds_stems() {
        let text = "![a](images/one.png) and ![b](images/two-2_x.png)\n\
                    ![c](images/x.svg) again ![a](images/one.png)";
        assert_eq!(referenced_images(text), set(&["one", "two-2_x"]));
    }

    #[test]
    fn no_images_is_a_problem() {
        assert_eq!(
            problems("text", &set(&[]), &["a"]),
            ["the manual references no images"]
        );
    }

    #[test]
    fn image_without_scenario_is_named() {
        let found = problems("images/a.png images/b.png", &set(&["a", "b"]), &["a"]);
        assert_eq!(found, [r#"manual images without a scenario: ["b"]"#]);
    }

    #[test]
    fn unused_png_is_named() {
        let found = problems("images/a.png", &set(&["a", "z"]), &["a"]);
        assert_eq!(found, [r#"images the manual does not use: ["z"]"#]);
    }

    #[test]
    fn consistent_manual_has_no_problems() {
        let found = problems("images/a.png", &set(&["a"]), &["a", "b"]);
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn check_dir_reads_manual_and_images() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir(dir.path().join("images")).expect("images dir");
        std::fs::write(dir.path().join("user-manual.md"), "![a](images/a.png)").expect("manual");
        std::fs::write(dir.path().join("images/a.png"), b"").expect("png");
        std::fs::write(dir.path().join("images/notes.txt"), b"").expect("txt");
        assert_eq!(
            check_dir(dir.path(), &["a"]).expect("reads"),
            Vec::<String>::new()
        );
        assert_eq!(
            check_dir(dir.path(), &[]).expect("reads"),
            [r#"manual images without a scenario: ["a"]"#]
        );
    }

    #[test]
    fn check_dir_missing_manual_errs() {
        let dir = tempfile::tempdir().expect("temp dir");
        let err = check_dir(dir.path(), &[]).expect_err("no manual");
        assert!(err.contains("user-manual.md"), "{err}");
    }
}
