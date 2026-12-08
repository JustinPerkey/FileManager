//! `dbmanager-config`: the config reference contains the tests' example.

use std::path::Path;

use crate::read_text;

const DATA: &str = "crates/fm-dbmanager/src/test_data.rs";
const DOC: &str = "docs/dbmanager-config.md";
const MARKER: &str = "pub const EXAMPLE: &str = r";

/// The content of the raw string literal that starts at the line beginning
/// `pub const EXAMPLE: &str = r` in `source`.
///
/// # Errors
/// The marker or the literal's terminator is missing.
pub fn extract_raw_string(source: &str) -> Result<String, String> {
    let source = source.replace("\r\n", "\n");
    let source = source.as_str();
    let start = source
        .lines()
        .scan(0usize, |off, l| {
            let at = *off;
            *off += l.len() + 1;
            Some((at, l))
        })
        .find(|(_, l)| l.starts_with(MARKER))
        .map(|(at, _)| at + MARKER.len())
        .ok_or_else(|| format!("{DATA} has no line starting `{MARKER}`"))?;
    let rest = &source[start..];
    let hashes = rest.bytes().take_while(|b| *b == b'#').count();
    let rest = rest[hashes..]
        .strip_prefix('"')
        .ok_or_else(|| format!("{DATA}: EXAMPLE is not a raw string literal"))?;
    let end = format!("\"{}", "#".repeat(hashes));
    let at = rest
        .find(&end)
        .ok_or_else(|| format!("{DATA}: the EXAMPLE literal is not terminated"))?;
    Ok(rest[..at].to_string())
}

/// The reasons `docs/dbmanager-config.md` does not contain the example.
#[must_use]
pub fn check_dbmanager_config(root: &Path) -> Vec<String> {
    let example = match read_text(root, DATA).and_then(|s| extract_raw_string(&s)) {
        Ok(e) => e,
        Err(e) => return vec![e],
    };
    let doc = match read_text(root, DOC) {
        Ok(d) => d,
        Err(e) => return vec![e],
    };
    if doc.contains(&example) {
        vec![]
    } else {
        vec![format!(
            "{DOC} does not contain the example of {DATA} verbatim"
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA_TEXT: &str = "use x;\n\npub const EXAMPLE: &str = r#\"a \"q\" # b\nline 2\n\"#;\n";

    #[test]
    fn raw_string_is_extracted() {
        assert_eq!(
            extract_raw_string(DATA_TEXT).unwrap(),
            "a \"q\" # b\nline 2\n"
        );
        assert_eq!(
            extract_raw_string("pub const EXAMPLE: &str = r\"plain\";").unwrap(),
            "plain"
        );
    }

    #[test]
    fn crlf_source_is_extracted() {
        let crlf = DATA_TEXT.replace('\n', "\r\n");
        assert_eq!(
            extract_raw_string(&crlf).unwrap(),
            extract_raw_string(DATA_TEXT).unwrap()
        );
    }

    #[test]
    fn missing_marker_fails() {
        assert!(extract_raw_string("const X: &str = r\"a\";").is_err());
    }

    #[test]
    fn unterminated_literal_fails() {
        assert!(extract_raw_string("pub const EXAMPLE: &str = r#\"abc\" ;").is_err());
    }

    fn root_with(doc: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("crates/fm-dbmanager/src")).unwrap();
        std::fs::create_dir_all(dir.path().join("docs")).unwrap();
        std::fs::write(dir.path().join(DATA), DATA_TEXT).unwrap();
        std::fs::write(dir.path().join(DOC), doc).unwrap();
        dir
    }

    #[test]
    fn doc_with_example_passes() {
        let dir = root_with("intro\n```\na \"q\" # b\nline 2\n```\n");
        assert_eq!(check_dbmanager_config(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn doc_without_example_fails() {
        let dir = root_with("intro\na \"q\" # b\nline 3\n");
        let r = check_dbmanager_config(dir.path());
        assert_eq!(r.len(), 1);
        assert!(r[0].contains("does not contain the example"));
    }

    #[test]
    fn crlf_doc_passes() {
        let dir = root_with("intro\r\na \"q\" # b\r\nline 2\r\n");
        assert_eq!(check_dbmanager_config(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn missing_doc_is_a_failure_naming_it() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(dir.path().join("crates/fm-dbmanager/src")).unwrap();
        std::fs::write(dir.path().join(DATA), DATA_TEXT).unwrap();
        let r = check_dbmanager_config(dir.path());
        assert_eq!(r.len(), 1);
        assert!(r[0].contains("docs/dbmanager-config.md"));
    }

    #[test]
    fn missing_file_is_a_failure_naming_it() {
        let dir = tempfile::tempdir().expect("temp dir");
        let r = check_dbmanager_config(dir.path());
        assert!(r[0].contains("test_data.rs"));
    }
}
