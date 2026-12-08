//! `gpui-messages`: the pinned GPUI Windows backend still reports a skipped
//! dropped name with the texts `path_loss` matches, at error level.

use std::path::{Path, PathBuf};
use std::process::Command;

use fm_ui::platform::path_loss::{PATH_LOSS_MESSAGE, UNREADABLE_NAME_MESSAGE};

const PACKAGE: &str = "gpui-pre-windows";
const HINT: &str = "GPUI changed how it reports undeliverable dropped names; update \
                    crates/fm-ui/src/platform/path_loss.rs";

/// The `manifest_path` of the one package called `name` in `cargo metadata` JSON.
///
/// # Errors
/// The JSON is invalid, or the package is missing or present more than once.
pub fn find_package_manifest(json: &str, name: &str) -> Result<PathBuf, String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("cargo metadata is not JSON: {e}"))?;
    let found: Vec<&str> = v["packages"]
        .as_array()
        .map_or_default(Vec::as_slice)
        .iter()
        .filter(|p| p["name"] == name)
        .filter_map(|p| p["manifest_path"].as_str())
        .collect();
    match found.as_slice() {
        [one] => Ok(PathBuf::from(one)),
        [] => Err(format!("{name} is not in the dependency graph")),
        _ => Err(format!("{name} is in the dependency graph more than once")),
    }
}

/// The reasons (one per message) `sources` lacks `log::error!("<message>`.
#[must_use]
pub fn missing_messages(sources: &str, messages: &[&str]) -> Vec<String> {
    messages
        .iter()
        .filter(|m| !sources.contains(&format!("log::error!(\"{m}")))
        .map(|m| format!("{PACKAGE} no longer logs \"{m}\" at error level. {HINT}"))
        .collect()
}

/// Every `*.rs` file under `dir`, concatenated.
fn read_sources(dir: &Path, out: &mut String) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            read_sources(&path, out)?;
        } else if path.extension().is_some_and(|x| x == "rs") {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            out.push_str(&text);
        }
    }
    Ok(())
}

fn sources_under(manifest: &Path) -> Result<String, String> {
    let src = manifest
        .parent()
        .ok_or_else(|| format!("{} has no parent", manifest.display()))?
        .join("src");
    let mut out = String::new();
    read_sources(&src, &mut out)?;
    Ok(out)
}

fn metadata(root: &Path) -> Result<String, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("cargo metadata is not UTF-8: {e}"))
}

/// The reasons the pinned GPUI no longer logs the messages `path_loss` matches.
#[must_use]
pub fn check_gpui_messages(root: &Path) -> Vec<String> {
    let sources = metadata(root)
        .and_then(|json| find_package_manifest(&json, PACKAGE))
        .and_then(|manifest| sources_under(&manifest));
    match sources {
        Ok(s) => missing_messages(&s, &[PATH_LOSS_MESSAGE, UNREADABLE_NAME_MESSAGE]),
        Err(e) => vec![e],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const META: &str = r#"{"packages":[
        {"name":"other","manifest_path":"/r/other/Cargo.toml"},
        {"name":"gpui-pre-windows","manifest_path":"/r/gpw/Cargo.toml"}]}"#;

    #[test]
    fn finds_gpui_pre_windows_manifest() {
        assert_eq!(
            find_package_manifest(META, PACKAGE).unwrap(),
            PathBuf::from("/r/gpw/Cargo.toml")
        );
    }

    #[test]
    fn missing_package_fails() {
        assert!(find_package_manifest(r#"{"packages":[]}"#, PACKAGE).is_err());
    }

    #[test]
    fn duplicate_package_fails() {
        let json = r#"{"packages":[
            {"name":"gpui-pre-windows","manifest_path":"/a/Cargo.toml"},
            {"name":"gpui-pre-windows","manifest_path":"/b/Cargo.toml"}]}"#;
        assert!(find_package_manifest(json, PACKAGE).is_err());
    }

    const BOTH: &str = "log::error!(\"alpha {}\", x); log::error!(\"beta\");";

    #[test]
    fn both_messages_present_passes() {
        assert_eq!(
            missing_messages(BOTH, &["alpha", "beta"]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn one_message_missing_names_it() {
        let r = missing_messages(BOTH, &["alpha", "gamma"]);
        assert_eq!(r.len(), 1);
        assert!(r[0].contains("gamma"));
        assert!(r[0].contains("path_loss.rs"));
    }

    #[test]
    fn warn_level_does_not_count() {
        let r = missing_messages("log::warn!(\"alpha\");", &["alpha"]);
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn sources_are_read_recursively() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("src/sub")).unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "").unwrap();
        std::fs::write(dir.path().join("src/a.rs"), "AAA").unwrap();
        std::fs::write(dir.path().join("src/sub/b.rs"), "BBB").unwrap();
        std::fs::write(dir.path().join("src/c.txt"), "CCC").unwrap();
        let s = sources_under(&dir.path().join("Cargo.toml")).unwrap();
        assert!(s.contains("AAA") && s.contains("BBB") && !s.contains("CCC"));
    }
}
