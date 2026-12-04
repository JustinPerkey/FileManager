//! Strings the shared UI shows.

/// The default label of a confirmation dialog's cancel button.
pub const CANCEL: &str = "Cancel";

/// A shortcut's keys: alternatives, each a chord of key names in order.
/// `&[&["F5"], &["Ctrl", "R"]]` is "F5 or Ctrl+R".
pub type Keys = &'static [&'static [&'static str]];

/// Between two alternative chords in a hint.
pub const KEYS_OR: &str = " or ";

/// `keys` as one line: each chord's names joined by `+`, alternatives by
/// [`KEYS_OR`]. An empty `keys` gives "".
#[must_use]
pub fn key_hint(keys: Keys) -> String {
    keys.iter()
        .map(|chord| chord.join("+"))
        .collect::<Vec<_>>()
        .join(KEYS_OR)
}

/// The longest explanatory tooltip or disabled reason, in characters.
pub const TOOLTIP_MAX_CHARS: usize = 60;

/// A button's tooltip: `what`, then `reason`, then "Shortcut: {keys}",
/// joined as sentences. `None` when all three are absent.
///
/// A part that is `None` or blank is left out. Parts are joined by ". ",
/// or by a space when the earlier part already ends in `.`, `…`, `?` or
/// `!`. Nothing is appended after the last part.
#[must_use]
pub fn button_tooltip(
    what: Option<&str>,
    reason: Option<&str>,
    keys: Option<&str>,
) -> Option<String> {
    let shortcut = keys
        .filter(|k| !k.trim().is_empty())
        .map(|k| format!("Shortcut: {k}"));
    let parts = [what, reason]
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .chain(shortcut)
        .filter(|p| !p.trim().is_empty());
    let mut out: Option<String> = None;
    for part in parts {
        out = Some(match out {
            None => part,
            Some(mut text) => {
                if text.ends_with(['.', '\u{2026}', '?', '!']) {
                    text.push(' ');
                } else {
                    text.push_str(". ");
                }
                text.push_str(&part);
                text
            }
        });
    }
    out
}

/// A button's tooltip naming its shortcut: "Shortcut: {keys}", or
/// "{tip}. Shortcut: {keys}" with a tooltip (no second mark after a tip
/// that already ends in one). Empty with no tip and empty `keys`.
#[must_use]
pub fn shortcut_tooltip(tip: Option<&str>, keys: &str) -> String {
    button_tooltip(tip, None, Some(keys)).unwrap_or_default()
}

/// A disclosure toggle's tooltip: "Show {what}" closed, "Hide {what}" open.
#[must_use]
pub fn disclosure_tooltip(open: bool, what: &str) -> String {
    if open {
        format!("Hide {what}")
    } else {
        format!("Show {what}")
    }
}

/// A dismiss button's tooltip.
pub const DISMISS_TOOLTIP: &str = "Hide this message";
/// What a "technical detail" disclosure shows or hides.
pub const DETAILS_WHAT: &str = "the technical detail";
/// The shortcuts help button's tooltip.
pub const SHORTCUTS_TOOLTIP: &str = "List this tool's keyboard shortcuts";
/// A dialog's cancel button's tooltip.
pub const CANCEL_TOOLTIP: &str = "Close without changing anything";

/// One row of a tool's shortcuts help, as copy. Views map it to the
/// widget's `ShortcutRow`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutText {
    pub keys: Keys,
    pub action: &'static str,
    pub when: &'static str,
    /// Listed only in developer mode.
    pub dev_only: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_hint_joins_chords_and_alternatives() {
        assert_eq!(key_hint(&[&["F5"], &["Ctrl", "R"]]), "F5 or Ctrl+R");
        assert_eq!(key_hint(&[&["Ctrl", "Enter"]]), "Ctrl+Enter");
        assert_eq!(key_hint(&[&["F8"]]), "F8");
        assert_eq!(key_hint(&[]), "");
    }

    #[test]
    fn shortcut_tooltip_forms() {
        assert_eq!(shortcut_tooltip(None, "Ctrl+O"), "Shortcut: Ctrl+O");
        assert_eq!(
            shortcut_tooltip(Some("Dismiss"), "Esc"),
            "Dismiss. Shortcut: Esc"
        );
    }

    #[test]
    fn shortcut_tooltip_no_double_period() {
        assert_eq!(
            shortcut_tooltip(Some("Done."), "Esc"),
            "Done. Shortcut: Esc"
        );
        assert_eq!(shortcut_tooltip(None, ""), "");
    }

    #[test]
    fn button_tooltip_parts_and_punctuation() {
        let t = button_tooltip;
        assert_eq!(
            t(
                Some("Read the manifest again from disk"),
                None,
                Some("F5 or Ctrl+R")
            )
            .as_deref(),
            Some("Read the manifest again from disk. Shortcut: F5 or Ctrl+R")
        );
        assert_eq!(
            t(
                Some("Write the archive and verify it before replacing anything"),
                Some("A build is running"),
                Some("Ctrl+Enter")
            )
            .as_deref(),
            Some(
                "Write the archive and verify it before replacing anything. A build is running. Shortcut: Ctrl+Enter"
            )
        );
        assert_eq!(
            t(
                Some("Choose where the archive is written"),
                Some("Open a manifest first"),
                None
            )
            .as_deref(),
            Some("Choose where the archive is written. Open a manifest first")
        );
        assert_eq!(
            t(
                Some("Run the first step that has not passed yet"),
                Some("A step is running."),
                None
            )
            .as_deref(),
            Some("Run the first step that has not passed yet. A step is running.")
        );
        assert_eq!(
            t(Some("Wait\u{2026}"), None, Some("Esc")).as_deref(),
            Some("Wait\u{2026} Shortcut: Esc")
        );
        assert_eq!(
            t(Some("Really?"), Some("No!"), Some("Esc")).as_deref(),
            Some("Really? No! Shortcut: Esc")
        );
        assert_eq!(
            t(None, None, Some("Ctrl+O")).as_deref(),
            Some("Shortcut: Ctrl+O")
        );
        assert_eq!(
            t(None, Some("Nothing to go back to"), None).as_deref(),
            Some("Nothing to go back to")
        );
        assert_eq!(t(None, None, None), None);
        assert_eq!(t(Some(""), Some("  "), None), None);
    }

    #[test]
    fn button_tooltip_every_combination() {
        let (w, r, k) = ("What", "Why not", "Esc");
        for mask in 0..8u8 {
            let what = (mask & 1 != 0).then_some(w);
            let reason = (mask & 2 != 0).then_some(r);
            let keys = (mask & 4 != 0).then_some(k);
            let mut expected = Vec::new();
            if let Some(w) = what {
                expected.push(w.to_owned());
            }
            if let Some(r) = reason {
                expected.push(r.to_owned());
            }
            if keys.is_some() {
                expected.push("Shortcut: Esc".to_owned());
            }
            let expected = (!expected.is_empty()).then(|| expected.join(". "));
            assert_eq!(button_tooltip(what, reason, keys), expected, "mask {mask}");
        }
    }

    #[test]
    fn disclosure_tooltip_forms() {
        assert_eq!(
            disclosure_tooltip(false, DETAILS_WHAT),
            "Show the technical detail"
        );
        assert_eq!(
            disclosure_tooltip(true, DETAILS_WHAT),
            "Hide the technical detail"
        );
    }

    #[test]
    fn shared_tooltips_fit() {
        let hidden = disclosure_tooltip(true, "");
        let shown = disclosure_tooltip(false, "");
        for (name, text) in [
            ("DISMISS_TOOLTIP", DISMISS_TOOLTIP),
            ("SHORTCUTS_TOOLTIP", SHORTCUTS_TOOLTIP),
            ("CANCEL_TOOLTIP", CANCEL_TOOLTIP),
            ("DETAILS_WHAT", DETAILS_WHAT),
            ("disclosure_tooltip(true)", &hidden),
            ("disclosure_tooltip(false)", &shown),
        ] {
            let n = text.chars().count();
            assert!(n > 0 && n <= TOOLTIP_MAX_CHARS, "{name}: {n} chars");
            assert!(!text.ends_with('.'), "{name} ends with a period");
        }
    }
}
