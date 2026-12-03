//! The Database Manager's shortcuts help rows: every row of
//! `text::SHORTCUTS`, the developer-mode ones only while developer mode is on.

use crate::tools::dbmanager::text;
use fm_ui::widgets::shortcuts_help::ShortcutRow;

/// The rows the help lists: every row, but the developer-mode ones only when
/// `dev` is on.
#[must_use]
pub fn rows(dev: bool) -> Vec<ShortcutRow> {
    text::SHORTCUTS
        .iter()
        .filter(|row| dev || !row.dev_only)
        .map(|row| ShortcutRow {
            keys: row.keys.iter().map(|chord| chord.to_vec()).collect(),
            action: row.action.into(),
            when: row.when.into(),
        })
        .collect()
}
