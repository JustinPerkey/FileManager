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

/// A button's tooltip naming its shortcut: "Shortcut: {keys}", or
/// "{tip}. Shortcut: {keys}" with a tooltip.
#[must_use]
pub fn shortcut_tooltip(tip: Option<&str>, keys: &str) -> String {
    match tip {
        Some(tip) => format!("{tip}. Shortcut: {keys}"),
        None => format!("Shortcut: {keys}"),
    }
}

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
}
