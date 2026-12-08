//! `design`: DESIGN.md's front matter equals `fm_ui::theme::tokens`.

use std::collections::HashMap;
use std::path::Path;

use fm_ui::theme::tokens::{self, Colors, Rgb, DARK, LIGHT};

use crate::read_text;

const FILE: &str = "DESIGN.md";

/// The reasons `DESIGN.md` under `root` disagrees with the tokens.
#[must_use]
pub fn check_design(root: &Path) -> Vec<String> {
    match read_text(root, FILE) {
        Ok(md) => check_front_matter(&md),
        Err(e) => vec![e],
    }
}

fn body(md: &str) -> Result<&str, String> {
    let rest = md
        .strip_prefix("---\n")
        .ok_or("DESIGN.md has no front matter")?;
    let end = rest
        .find("\n---")
        .ok_or("DESIGN.md front matter is not closed")?;
    Ok(&rest[..end])
}

fn kv(line: &str) -> Option<(String, String)> {
    line.trim().split_once(':').map(|(k, v)| {
        (
            k.trim().trim_matches('"').to_string(),
            v.trim().trim_matches('"').to_string(),
        )
    })
}

/// The `key: "value"` lines of one section.
fn section(body: &str, name: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut inside = false;
    for line in body.lines() {
        if !line.starts_with(' ') {
            inside = line.trim_end() == format!("{name}:");
        } else if inside {
            out.extend(kv(line));
        }
    }
    out
}

/// The keys of one group of a section (group lines indented 2, keys 4);
/// `None` when the group or section is missing.
fn group(body: &str, name: &str, group: &str) -> Option<HashMap<String, String>> {
    let mut out = HashMap::new();
    let (mut in_section, mut in_group, mut found) = (false, false, false);
    for line in body.lines() {
        if !line.starts_with(' ') {
            in_section = line.trim_end() == format!("{name}:");
            in_group = false;
            continue;
        }
        if !in_section {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 2 {
            in_group = line.trim_end().ends_with(':')
                && line.trim().trim_end_matches(':').trim_matches('"') == group;
            found |= in_group;
        } else if indent == 4 && in_group {
            out.extend(kv(line));
        }
    }
    found.then_some(out)
}

fn hex(v: &str) -> Option<Rgb> {
    let digits = v.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(digits, 16).ok()?;
    let b = n.to_be_bytes();
    Some(Rgb(b[1], b[2], b[3]))
}

fn num(v: &str, unit: &str) -> Option<f32> {
    v.trim_end_matches(unit).parse().ok()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

fn check_colors(sec: &HashMap<String, String>, out: &mut Vec<String>) {
    for (suffix, set) in [("", &LIGHT), ("-dark", &DARK)] {
        let Colors {
            bg,
            surface,
            surface_sunken,
            border,
            text,
            text_muted,
            accent,
            accent_text,
            ok,
            warn,
            danger,
            focus_ring,
            ..
        } = *set;
        for (name, want) in [
            ("bg", bg),
            ("surface", surface),
            ("surface-sunken", surface_sunken),
            ("border", border),
            ("text", text),
            ("text-muted", text_muted),
            ("accent", accent),
            ("accent-text", accent_text),
            ("ok", ok),
            ("warn", warn),
            ("danger", danger),
            ("focus-ring", focus_ring),
        ] {
            let key = format!("{name}{suffix}");
            match sec.get(&key).map(|v| (v, hex(v))) {
                None => out.push(format!("colors has no {key}")),
                Some((v, None)) => out.push(format!("colors {key} {v} is not #rrggbb")),
                Some((v, Some(got))) if got != want => {
                    out.push(format!("colors {key} is {v}, tokens say {want:?}"));
                }
                Some(_) => {}
            }
        }
    }
}

fn check_scalar(
    sec: &HashMap<String, String>,
    what: &str,
    key: &str,
    want: f32,
    out: &mut Vec<String>,
) {
    match sec.get(key).and_then(|v| num(v, "px")) {
        None => out.push(format!("{what} has no usable {key}")),
        Some(got) if !close(got, want) => {
            out.push(format!("{what} {key} is {got}px, tokens say {want}px"));
        }
        Some(_) => {}
    }
}

fn check_typography(body: &str, out: &mut Vec<String>) {
    let mono: Vec<String> = tokens::FONT_MONO.iter().map(|f| (*f).to_string()).collect();
    let ui = vec![tokens::FONT_UI.to_string()];
    for (name, size, families) in [
        ("title", tokens::FONT_SIZE_XL, &ui),
        ("heading", tokens::FONT_SIZE_LG, &ui),
        ("body", tokens::FONT_SIZE_MD, &ui),
        ("small", tokens::FONT_SIZE_SM, &ui),
        ("mono", tokens::FONT_SIZE_MD, &mono),
    ] {
        let Some(g) = group(body, "typography", name) else {
            out.push(format!("typography has no group {name}"));
            continue;
        };
        match g.get("fontSize") {
            Some(v) if num(v, "rem").is_some_and(|n| close(n, size)) => {}
            Some(v) => out.push(format!("typography {name} fontSize {v} is not {size} rem")),
            None => out.push(format!("typography {name} has no fontSize")),
        }
        match g.get("lineHeight").map(|v| (v, v.parse::<f32>())) {
            Some((_, Ok(n))) if close(n, tokens::LINE_HEIGHT) => {}
            Some((v, _)) => out.push(format!("typography {name} lineHeight {v}")),
            None => out.push(format!("typography {name} has no lineHeight")),
        }
        match g.get("fontFamily") {
            Some(v) => {
                let got: Vec<String> = v.split(',').map(|f| f.trim().to_string()).collect();
                if &got != families {
                    out.push(format!(
                        "typography {name} fontFamily {got:?} is not {families:?}"
                    ));
                }
            }
            None => out.push(format!("typography {name} has no fontFamily")),
        }
    }
}

/// Every disagreement between a DESIGN.md text (`\n` line ends) and the tokens.
#[must_use]
pub fn check_front_matter(md: &str) -> Vec<String> {
    let body = match body(md) {
        Ok(b) => b,
        Err(e) => return vec![e],
    };
    let mut out = Vec::new();
    check_typography(body, &mut out);
    check_colors(&section(body, "colors"), &mut out);
    check_scalar(
        &section(body, "rounded"),
        "rounded",
        "md",
        tokens::RADIUS,
        &mut out,
    );
    let spacing = section(body, "spacing");
    for (key, want) in [
        ("1", tokens::SPACE_1),
        ("2", tokens::SPACE_2),
        ("3", tokens::SPACE_3),
        ("4", tokens::SPACE_4),
        ("5", tokens::SPACE_5),
        ("6", tokens::SPACE_6),
    ] {
        check_scalar(&spacing, "spacing", key, want, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    fn h(c: Rgb) -> String {
        format!("\"#{:02x}{:02x}{:02x}\"", c.0, c.1, c.2)
    }

    /// A front matter in DESIGN.md's shape, written from the tokens.
    fn good() -> String {
        let mut s = String::from("---\nname: x\ncolors:\n");
        for (suffix, c) in [("", &LIGHT), ("-dark", &DARK)] {
            for (n, v) in [
                ("bg", c.bg),
                ("surface", c.surface),
                ("surface-sunken", c.surface_sunken),
                ("border", c.border),
                ("text", c.text),
                ("text-muted", c.text_muted),
                ("accent", c.accent),
                ("accent-text", c.accent_text),
                ("ok", c.ok),
                ("warn", c.warn),
                ("danger", c.danger),
                ("focus-ring", c.focus_ring),
            ] {
                writeln!(s, "  {n}{suffix}: {}", h(v)).unwrap();
            }
        }
        write!(s, "rounded:\n  md: {}px\nspacing:\n", tokens::RADIUS).unwrap();
        for (k, v) in [
            (1, tokens::SPACE_1),
            (2, tokens::SPACE_2),
            (3, tokens::SPACE_3),
            (4, tokens::SPACE_4),
            (5, tokens::SPACE_5),
            (6, tokens::SPACE_6),
        ] {
            writeln!(s, "  \"{k}\": {v}px").unwrap();
        }
        s += "typography:\n";
        for (g, size, fam) in [
            ("title", tokens::FONT_SIZE_XL, tokens::FONT_UI.to_string()),
            ("heading", tokens::FONT_SIZE_LG, tokens::FONT_UI.to_string()),
            ("body", tokens::FONT_SIZE_MD, tokens::FONT_UI.to_string()),
            ("small", tokens::FONT_SIZE_SM, tokens::FONT_UI.to_string()),
            ("mono", tokens::FONT_SIZE_MD, tokens::FONT_MONO.join(", ")),
        ] {
            write!(s, "  {g}:\n    fontFamily: \"{fam}\"\n    fontSize: \"{size}rem\"\n    lineHeight: {}\n", tokens::LINE_HEIGHT).unwrap();
        }
        s + "---\n\n# Body\n"
    }

    #[test]
    fn front_matter_from_tokens_passes() {
        assert_eq!(check_front_matter(&good()), Vec::<String>::new());
    }

    #[test]
    fn wrong_heading_size_fails() {
        let md = good().replace(
            &format!("fontSize: \"{}rem\"", tokens::FONT_SIZE_LG),
            "fontSize: \"1.1rem\"",
        );
        let r = check_front_matter(&md);
        assert!(
            r.iter().any(|x| x.contains("typography heading fontSize")),
            "{r:?}"
        );
    }

    #[test]
    fn missing_small_group_fails() {
        let md = good();
        let at = md.find("  small:\n").unwrap();
        let end = at + md[at..].find("  mono:\n").unwrap();
        let r = check_front_matter(&format!("{}{}", &md[..at], &md[end..]));
        assert!(
            r.iter()
                .any(|x| x.contains("typography has no group small")),
            "{r:?}"
        );
    }

    #[test]
    fn wrong_dark_colour_fails() {
        let want = format!("bg-dark: {}", h(DARK.bg));
        let md = good().replace(&want, "bg-dark: \"#000001\"");
        let r = check_front_matter(&md);
        assert!(r.iter().any(|x| x.contains("bg-dark")), "{r:?}");
    }

    #[test]
    fn crlf_front_matter_passes() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::write(dir.path().join(FILE), good().replace('\n', "\r\n")).unwrap();
        assert_eq!(check_design(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn missing_file_is_a_failure_naming_it() {
        let dir = tempfile::tempdir().expect("temp dir");
        let r = check_design(dir.path());
        assert_eq!(r.len(), 1);
        assert!(r[0].contains("DESIGN.md"));
    }
}
