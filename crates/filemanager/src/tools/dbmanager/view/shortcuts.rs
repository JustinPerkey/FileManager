//! The Database Manager's shortcuts help rows. U12 completes the table.

use fm_ui::widgets::shortcuts_help::ShortcutRow;

/// The rows the help lists.
#[must_use]
pub fn rows() -> Vec<ShortcutRow> {
    vec![
        ShortcutRow {
            keys: vec![vec!["Ctrl", "O"]],
            action: "Open database\u{2026}".into(),
            when: "Always".into(),
        },
        ShortcutRow {
            keys: vec![vec!["F5"], vec!["Ctrl", "R"]],
            action: "Reload".into(),
            when: "A database is open".into(),
        },
        ShortcutRow {
            keys: vec![vec!["F8"]],
            action: "Show config problems".into(),
            when: "The config has problems".into(),
        },
        ShortcutRow {
            keys: vec![vec!["Alt", "Left"]],
            action: "Back".into(),
            when: "There is an earlier place".into(),
        },
        ShortcutRow {
            keys: vec![vec!["Alt", "Right"]],
            action: "Forward".into(),
            when: "There is a later place".into(),
        },
        ShortcutRow {
            keys: vec![vec!["Ctrl", "F"]],
            action: "Search the list".into(),
            when: "The table can be searched".into(),
        },
        ShortcutRow {
            keys: vec![vec!["F6"], vec!["Shift", "F6"]],
            action: "Move between the panes".into(),
            when: "More than one pane shows".into(),
        },
    ]
}
