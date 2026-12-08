use std::collections::HashMap;

use gpui::{Hsla, TestAppContext, VisualTestContext, WindowAppearance};
use gpui_component::{ActiveTheme as _, ThemeMode};

use super::tokens::{self, Rgb, DARK, LIGHT};
use super::{apply, follow, hsla, hsla_a, observer_registrations, palette, set_override};

/// DESIGN.md, embedded when the tests compile (so cargo rebuilds them when it
/// changes or moves), with `\r\n` read as `\n`: a Windows checkout may
/// convert line endings, and the parsers below split on `\n`.
fn design_md() -> String {
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../DESIGN.md")).replace("\r\n", "\n")
}

/// A text file of the repository with `\r\n` read as `\n`: a Windows checkout
/// may convert line endings, and the parsers below split on `\n`.
fn read_text(path: &std::path::Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
        .replace("\r\n", "\n")
}

fn hex(v: &str) -> Rgb {
    let n = u32::from_str_radix(v.trim_start_matches('#'), 16).expect("hex colour");
    let bytes = n.to_be_bytes();
    Rgb(bytes[1], bytes[2], bytes[3])
}

fn px(v: &str) -> f32 {
    v.trim_end_matches("px").parse().expect("px")
}

fn rem(v: &str) -> f32 {
    v.trim_end_matches("rem").parse().expect("rem")
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

/// A `key: "value"` line of the front matter's section, by section name.
fn front_matter_section(md: &str, section: &str) -> HashMap<String, String> {
    let body = md.strip_prefix("---\n").expect("front matter");
    let body = &body[..body.find("\n---").expect("front matter end")];
    let mut out = HashMap::new();
    let mut inside = false;
    for line in body.lines() {
        if !line.starts_with(' ') {
            inside = line.trim_end() == format!("{section}:");
            continue;
        }
        if inside {
            if let Some((k, v)) = line.trim().split_once(':') {
                out.insert(
                    k.trim().trim_matches('"').to_string(),
                    v.trim().trim_matches('"').to_string(),
                );
            }
        }
    }
    out
}

/// The keys of one group inside a front-matter section (`typography` ->
/// `title` -> `fontSize` ...): group lines are indented two spaces, their keys
/// four. A missing group or section is `None`, never an empty map.
fn front_matter_group(md: &str, section: &str, group: &str) -> Option<HashMap<String, String>> {
    let body = md.strip_prefix("---\n").expect("front matter");
    let body = &body[..body.find("\n---").expect("front matter end")];
    let mut out = HashMap::new();
    let (mut in_section, mut in_group, mut found) = (false, false, false);
    for line in body.lines() {
        if !line.starts_with(' ') {
            in_section = line.trim_end() == format!("{section}:");
            in_group = false;
            continue;
        }
        if !in_section {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 2 {
            in_group = line.trim().trim_end_matches(':').trim_matches('"') == group
                && line.trim_end().ends_with(':');
            found |= in_group;
        } else if indent == 4 && in_group {
            if let Some((k, v)) = line.trim().split_once(':') {
                out.insert(
                    k.trim().trim_matches('"').to_string(),
                    v.trim().trim_matches('"').to_string(),
                );
            }
        }
    }
    found.then_some(out)
}

/// The type scale of the front matter against the tokens: every group's size,
/// line height and families.
fn check_typography(md: &str) {
    let mono: Vec<String> = tokens::FONT_MONO.iter().map(|f| (*f).to_string()).collect();
    let ui = vec![tokens::FONT_UI.to_string()];
    for (group, size, families) in [
        ("title", tokens::FONT_SIZE_XL, &ui),
        ("heading", tokens::FONT_SIZE_LG, &ui),
        ("body", tokens::FONT_SIZE_MD, &ui),
        ("small", tokens::FONT_SIZE_SM, &ui),
        ("mono", tokens::FONT_SIZE_MD, &mono),
    ] {
        let g = front_matter_group(md, "typography", group)
            .unwrap_or_else(|| panic!("DESIGN.md typography has no group {group}"));
        let get = |key: &str| {
            g.get(key)
                .unwrap_or_else(|| panic!("typography {group} has no {key}"))
        };
        assert!(
            close(rem(get("fontSize")), size),
            "typography {group} fontSize {} is not {size} rem",
            get("fontSize")
        );
        let line: f32 = get("lineHeight").parse().expect("lineHeight");
        assert!(
            close(line, tokens::LINE_HEIGHT),
            "typography {group} lineHeight {line}"
        );
        let got: Vec<String> = get("fontFamily")
            .split(',')
            .map(|f| f.trim().to_string())
            .collect();
        assert_eq!(&got, families, "typography {group} fontFamily");
    }
}

#[test]
fn design_md_matches_tokens() {
    check_design_md(&design_md());
}

fn check_design_md(md: &str) {
    check_typography(md);
    let colors = front_matter_section(md, "colors");
    for (suffix, set) in [("", &LIGHT), ("-dark", &DARK)] {
        let c = |name: &str| hex(&colors[&format!("{name}{suffix}")]);
        assert_eq!(set.bg, c("bg"), "bg{suffix}");
        assert_eq!(set.surface, c("surface"), "surface{suffix}");
        assert_eq!(set.surface_sunken, c("surface-sunken"), "sunken{suffix}");
        assert_eq!(set.border, c("border"), "border{suffix}");
        assert_eq!(set.text, c("text"), "text{suffix}");
        assert_eq!(set.text_muted, c("text-muted"), "muted{suffix}");
        assert_eq!(set.accent, c("accent"), "accent{suffix}");
        assert_eq!(set.accent_text, c("accent-text"), "accent-text{suffix}");
        assert_eq!(set.ok, c("ok"), "ok{suffix}");
        assert_eq!(set.warn, c("warn"), "warn{suffix}");
        assert_eq!(set.danger, c("danger"), "danger{suffix}");
        assert_eq!(set.focus_ring, c("focus-ring"), "focus-ring{suffix}");
    }
    let rounded = front_matter_section(md, "rounded");
    assert!(close(px(&rounded["md"]), tokens::RADIUS));
    let spacing = front_matter_section(md, "spacing");
    for (key, want) in [
        ("1", tokens::SPACE_1),
        ("2", tokens::SPACE_2),
        ("3", tokens::SPACE_3),
        ("4", tokens::SPACE_4),
        ("5", tokens::SPACE_5),
        ("6", tokens::SPACE_6),
    ] {
        assert!(close(px(&spacing[key]), want), "spacing {key}");
    }
}

/// WCAG relative luminance.
fn luminance(c: Rgb) -> f64 {
    let lin = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.039_28 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.0) + 0.7152 * lin(c.1) + 0.0722 * lin(c.2)
}

fn tokens_selection() -> f32 {
    super::SELECTION_ALPHA
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[test]
fn contrast_pairs_meet_4_5() {
    for (name, t) in [("light", &LIGHT), ("dark", &DARK)] {
        let mut pairs = Vec::new();
        for fg in [("text", t.text), ("text-muted", t.text_muted)] {
            for bg in [
                ("bg", t.bg),
                ("surface", t.surface),
                ("surface-sunken", t.surface_sunken),
            ] {
                pairs.push((fg, bg));
            }
        }
        pairs.push((("accent-text", t.accent_text), ("accent", t.accent)));
        for fg in [("ok", t.ok), ("warn", t.warn), ("danger", t.danger)] {
            pairs.push((fg, ("surface", t.surface)));
        }
        pairs.push((("danger", t.danger), ("surface-sunken", t.surface_sunken)));
        // Derived fills, composited as `apply` and the widgets do.
        let on_fill = ("accent-text", t.accent_text);
        for (fname, fill) in [("ok", t.ok), ("warn", t.warn), ("danger", t.danger)] {
            pairs.push((on_fill, (fname, fill)));
        }
        pairs.push((on_fill, ("primary-hover", t.accent.over(0.88, t.text))));
        pairs.push((on_fill, ("danger-hover", t.danger.over(0.88, t.text))));
        let selection = |under: Rgb| t.accent.over(tokens_selection(), under);
        pairs.push((
            ("text", t.text),
            ("selection over surface", selection(t.surface)),
        ));
        pairs.push((("text", t.text), ("selection over bg", selection(t.bg))));
        for ((fname, fg), (bname, bg)) in pairs {
            let ratio = contrast(fg, bg);
            assert!(ratio >= 4.5, "{name}: {fname} on {bname} is {ratio:.2}");
        }
    }
}

#[test]
fn scrollbar_thumb_is_derived_and_visible() {
    for (name, t, want) in [("light", &LIGHT, "#80858d"), ("dark", &DARK, "#7f838a")] {
        let thumb = t.text_muted.over(0.75, t.surface_sunken);
        assert_eq!(thumb, hex(want), "{name}: thumb");
        let ratio = contrast(thumb, t.surface_sunken);
        assert!(ratio >= 3.0, "{name}: thumb on track is {ratio:.2}");
    }
}

#[test]
fn over_composites_like_a_browser() {
    // 55% of #5b616b over #eef0f2, per channel, rounded.
    let r = LIGHT.text_muted.over(0.55, LIGHT.surface_sunken);
    assert_eq!(r, Rgb(157, 161, 168));
    assert_eq!(LIGHT.accent.over(1.0, LIGHT.bg), LIGHT.accent);
    assert_eq!(LIGHT.accent.over(0.0, LIGHT.bg), LIGHT.bg);
}

fn setup(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
}

/// One row per slot `apply` sets: the slot's name, its value, the token it
/// must hold (computed here from `tokens.rs`, not from the `Palette`).
#[gpui::test]
fn apply_sets_every_slot(cx: &mut TestAppContext) {
    setup(cx);
    for (mode, t) in [(ThemeMode::Light, &LIGHT), (ThemeMode::Dark, &DARK)] {
        cx.update(|cx| apply(mode, cx));
        let name = if mode.is_dark() { "dark" } else { "light" };
        let hover = |c: Rgb| hsla(c.over(0.88, t.text));
        cx.read(|cx| {
            let th = cx.theme();
            let mut rows: Vec<(&str, Hsla, Hsla)> = Vec::new();
            macro_rules! slots {
                ($want:expr => $($slot:ident),+ $(,)?) => {
                    $(rows.push((stringify!($slot), th.$slot, $want));)+
                };
            }
            slots!(hsla(t.bg) => background, list_head);
            slots!(hsla(t.text) => foreground, caret, popover_foreground, accent_foreground,
                button_foreground, secondary_foreground, sidebar_foreground,
                sidebar_accent_foreground);
            slots!(hsla(t.border) => border, input, sidebar_border, table_row_border,
                window_border, title_bar_border);
            slots!(hsla(t.text_muted.over(0.75, t.surface_sunken)) => scrollbar_thumb);
            slots!(hsla(t.surface_sunken) => muted, accent, sidebar, button_hover,
                button_active, secondary_hover, secondary_active, list_hover, list_active,
                table_hover, table_active, scrollbar, title_bar);
            slots!(hsla(t.text_muted) => muted_foreground, table_head_foreground,
                scrollbar_thumb_hover);
            slots!(hsla(t.surface) => popover, button, secondary, sidebar_accent,
                list_even, table, table_even, table_head);
            rows.push(("colors.list", th.colors.list, hsla(t.surface)));
            slots!(hsla(t.accent) => primary, button_primary, sidebar_primary, link, info,
                progress_bar, drag_border, list_active_border, table_active_border);
            slots!(hsla(t.focus_ring) => ring);
            slots!(hsla_a(t.accent, 0.3) => selection);
            slots!(hover(t.accent) => primary_hover, primary_active, button_primary_hover,
                button_primary_active, link_hover, link_active);
            slots!(hsla(t.accent_text) => primary_foreground, button_primary_foreground,
                sidebar_primary_foreground, info_foreground, success_foreground,
                warning_foreground, danger_foreground, button_danger_foreground);
            slots!(hsla(t.danger) => danger, button_danger);
            slots!(hover(t.danger) => danger_hover, danger_active, button_danger_hover,
                button_danger_active);
            slots!(hsla(t.ok) => success);
            slots!(hsla(t.warn) => warning);
            slots!(hsla_a(Rgb(0, 0, 0), t.scrim_alpha) => overlay);
            slots!(hsla_a(t.drop_overlay.0, t.drop_overlay.1) => drop_target);
            for (slot, got, want) in rows {
                assert_eq!(got, want, "{name}: {slot}");
            }
            assert_eq!(th.is_dark(), mode.is_dark());
            assert_eq!(th.font_size, gpui::px(tokens::REM));
            assert_eq!(th.mono_font_size, gpui::px(14.0));
            assert_eq!(th.radius, gpui::px(tokens::RADIUS));
            assert_eq!(th.radius_lg, gpui::px(tokens::RADIUS));
            assert!(!th.shadow);
            assert_eq!(th.font_family.as_ref(), tokens::FONT_UI);
            assert_eq!(palette(cx).bg, hsla(t.bg));
        });
    }
}

fn is_dark(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| cx.theme().is_dark())
}

#[gpui::test]
fn override_wins_over_appearance(cx: &mut TestAppContext) {
    setup(cx);
    let window = cx.add_window(|_, _| gpui::Empty);
    let vcx = &mut VisualTestContext::from_window(window.into(), cx);
    vcx.update(super::init);
    assert!(!is_dark(vcx));
    vcx.update(|_, cx| set_override(Some(ThemeMode::Dark), cx));
    assert!(is_dark(vcx));
    vcx.update(|_, cx| set_override(None, cx));
    assert!(!is_dark(vcx));
    // An override also beats a later appearance change.
    vcx.update(|_, cx| set_override(Some(ThemeMode::Light), cx));
    vcx.update(|_, cx| follow(WindowAppearance::Dark, cx));
    assert!(!is_dark(vcx));
    vcx.update(|_, cx| set_override(None, cx));
    assert!(is_dark(vcx));
}

#[gpui::test]
fn appearance_change_reapplies(cx: &mut TestAppContext) {
    setup(cx);
    let window = cx.add_window(|_, _| gpui::Empty);
    let vcx = &mut VisualTestContext::from_window(window.into(), cx);
    vcx.update(super::init);
    assert!(!is_dark(vcx));
    vcx.update(|_, cx| follow(WindowAppearance::Dark, cx));
    assert!(is_dark(vcx));
    assert_eq!(vcx.update(|_, cx| cx.theme().background), hsla(DARK.bg));
    vcx.update(|_, cx| follow(WindowAppearance::VibrantLight, cx));
    assert!(!is_dark(vcx));
    assert_eq!(vcx.update(|_, cx| cx.theme().background), hsla(LIGHT.bg));
}

#[gpui::test]
fn init_twice_registers_one_observer(cx: &mut TestAppContext) {
    setup(cx);
    let window = cx.add_window(|_, _| gpui::Empty);
    let vcx = &mut VisualTestContext::from_window(window.into(), cx);
    vcx.update(super::init);
    vcx.update(super::init);
    assert_eq!(vcx.update(|_, cx| observer_registrations(cx)), 1);
    assert!(!is_dark(vcx));
}

#[test]
fn crlf_checkouts_parse_the_same() {
    // A Windows runner may check the files out with CRLF line endings.
    let dir = tempfile::tempdir().expect("temp dir");
    let md = design_md();
    let path = dir.path().join("DESIGN.md");
    std::fs::write(&path, md.replace('\n', "\r\n")).expect("write");
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .starts_with("---\r\n"));
    let read = read_text(&path);
    assert_eq!(read, md);
    assert_eq!(
        front_matter_section(&read, "colors"),
        front_matter_section(&md, "colors")
    );
    for group in ["title", "heading", "body", "small", "mono"] {
        let lf = front_matter_group(&md, "typography", group);
        assert!(lf.is_some(), "{group}");
        assert_eq!(
            front_matter_group(&read, "typography", group),
            lf,
            "{group}"
        );
    }
}

#[test]
#[should_panic(expected = "typography heading fontSize")]
fn design_md_check_fails_on_a_wrong_size() {
    let md = design_md();
    let from = md.find("  heading:\n").expect("heading group");
    let old = "fontSize: \"1rem\"";
    let at = from + md[from..].find(old).expect("heading size");
    let altered = format!("{}fontSize: \"1.1rem\"{}", &md[..at], &md[at + old.len()..]);
    check_design_md(&altered);
}

#[test]
#[should_panic(expected = "typography has no group small")]
fn design_md_check_fails_on_a_missing_group() {
    let md = design_md();
    let at = md.find("  small:\n").expect("small group");
    let end = at + md[at..].find("  mono:\n").expect("mono group");
    check_design_md(&format!("{}{}", &md[..at], &md[end..]));
}
