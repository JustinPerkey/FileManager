//! The Database Manager's shortcuts help rows: the rows of `text::SHORTCUTS`
//! whose keys the view binds today. U12 removes the filter.

use crate::tools::dbmanager::text;
use fm_ui::text::Keys;
use fm_ui::widgets::shortcuts_help::ShortcutRow;

/// The keys the view binds today, in `text::SHORTCUTS` order.
const BOUND: &[Keys] = &[
    text::OPEN_KEYS,
    text::RELOAD_KEYS,
    text::SHOW_PROBLEMS_KEYS,
    text::SAVE_KEYS,
    text::NEW_KEYS,
    text::SEARCH_KEYS,
    text::BACK_KEYS,
    text::FORWARD_KEYS,
    text::PANES_KEYS,
    text::DELETE_KEYS,
];

/// The rows the help lists.
#[must_use]
pub fn rows() -> Vec<ShortcutRow> {
    text::SHORTCUTS
        .iter()
        .filter(|row| BOUND.contains(&row.keys))
        .map(|row| ShortcutRow {
            keys: row.keys.iter().map(|chord| chord.to_vec()).collect(),
            action: row.action.into(),
            when: row.when.into(),
        })
        .collect()
}
