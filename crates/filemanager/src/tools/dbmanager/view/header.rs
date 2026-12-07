//! The session header: the database (or the tool's name), the config line and
//! the actions.

use fm_dbmanager::config::ConfigStatus;
use fm_dbmanager::tool::{DbFileSlot, DbmanagerSnapshot};
use gpui::prelude::*;
use gpui::{div, px, Entity, IntoElement, SharedString};
use gpui_component::{h_flex, v_flex};

use super::shortcuts;
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::{tag_with_text, tag_with_tooltip, Tag as _};
use fm_ui::theme::tokens::{SPACE_1, SPACE_2, SPACE_4};
use fm_ui::widgets::button::tooltip_view;
use fm_ui::widgets::text::{h1, mono_small_muted, small};
use fm_ui::widgets::{button, tag, IconName, MenuButton, MenuItem, ShortcutsHelp};

/// The least width the title gets before the actions wrap under it (16rem).
const TITLE_BASIS: f32 = 256.0;

/// The Recent menu: file name as the label, folder as the detail, the whole
/// path as the tooltip. Renders nothing when `recent` is empty.
pub fn recent_menu(model: &Entity<DbmanagerModel>, recent: &[String]) -> MenuButton {
    let items = recent
        .iter()
        .map(|path| MenuItem {
            label: text::file_name(path).to_owned().into(),
            detail: folder(path).map(Into::into),
            tooltip: Some(path.clone().into()),
            disabled: false,
        })
        .collect();
    let model = model.clone();
    MenuButton::new("db-recent", text::RECENT)
        .items(items)
        .tooltip(text::RECENT_TOOLTIP)
        .on_select(move |index, _window, cx| {
            model.update(cx, |m, cx| m.open_recent(index, cx));
        })
}

/// The folder of a display path, `None` when it has none.
pub fn folder(path: &str) -> Option<String> {
    let name = text::file_name(path);
    let folder = path
        .strip_suffix(name)
        .map(|f| f.trim_end_matches(['\\', '/']))?;
    (!folder.is_empty()).then(|| folder.to_owned())
}

/// The config line's words, per status.
#[cfg(test)]
#[must_use]
pub fn config_line_text(s: &DbmanagerSnapshot) -> String {
    if s.config.status == ConfigStatus::Missing {
        return text::CONFIG_MISSING.to_owned();
    }
    format!(
        "{} {}",
        text::CONFIG_LABEL,
        s.config
            .display
            .as_deref()
            .unwrap_or(text::CONFIG_NO_LOCATION)
    )
}

/// The config line: "Config: <path>" with the path in mono, or the missing
/// notice.
pub fn config_line(s: &DbmanagerSnapshot) -> impl IntoElement {
    let row = h_flex().flex_wrap().gap_x(px(SPACE_1)).items_baseline();
    let row = if s.config.status == ConfigStatus::Missing {
        row.child(
            div()
                .child(small(text::CONFIG_MISSING))
                .debug_selector(|| "db-config-missing".to_string())
                .tag("db-config-missing"),
        )
    } else {
        row.child(small(text::CONFIG_LABEL)).child(
            div()
                .child(mono_small_muted(
                    s.config
                        .display
                        .clone()
                        .unwrap_or_else(|| text::CONFIG_NO_LOCATION.to_owned()),
                ))
                .debug_selector(|| "db-config-path".to_string())
                .tag("db-config-path"),
        )
    };
    row.debug_selector(|| "db-config-line".to_string())
        .tag("db-config-line")
}

/// Developer mode's Edit config.
fn edit_config_button(model: &Entity<DbmanagerModel>) -> impl IntoElement {
    let model = model.clone();
    button("db-edit-config", text::EDIT_CONFIG)
        .tooltip(text::EDIT_CONFIG_TOOLTIP)
        .shortcut(fm_ui::text::key_hint(text::EDIT_CONFIG_KEYS))
        .debug_selector("db-edit-config")
        .on_click(move |_, _, cx| model.update(cx, DbmanagerModel::edit_config))
        .tag("db-edit-config")
}

/// The backup line: "Backup:" in the body face, the file name in mono, the
/// whole path as the tooltip.
fn backup_line(path: &std::path::Path) -> impl IntoElement {
    let full = SharedString::from(path.display().to_string());
    let name = path
        .file_name()
        .map_or_else(|| full.to_string(), |n| n.to_string_lossy().into_owned());
    let line = div()
        .id("db-backup-line")
        .tooltip(tooltip_view(full.clone()))
        .child(
            h_flex()
                .flex_wrap()
                .gap_x(px(SPACE_1))
                .items_baseline()
                .child(tag_with_text(
                    small(text::BACKUP_LABEL),
                    "db-backup-label",
                    text::BACKUP_LABEL,
                ))
                .child(tag_with_text(
                    mono_small_muted(name.clone()),
                    "db-backup-name",
                    name,
                )),
        )
        .debug_selector(|| "db-backup-line".to_string());
    tag_with_tooltip(line, "db-backup-line", Some(full))
}

/// What the header shows.
pub struct HeaderProps<'a> {
    pub snapshot: Option<&'a DbmanagerSnapshot>,
    /// The open database; `None` when nothing is open.
    pub open: Option<&'a DbFileSlot>,
    /// A save runs: Reload waits, and says why.
    pub saving: bool,
    /// Developer mode is on: Edit config shows.
    pub can_edit_config: bool,
}

/// The header: the title block at the left, the actions at the right.
pub fn header(model: &Entity<DbmanagerModel>, props: &HeaderProps) -> impl IntoElement {
    let recent: &[String] = props.snapshot.map_or(&[], |s| s.recent.as_slice());
    let is_open = props.open.is_some();

    let open_button = {
        let model = model.clone();
        button("db-open", text::OPEN)
            .tooltip(text::OPEN_TOOLTIP)
            .shortcut(fm_ui::text::key_hint(text::OPEN_KEYS))
            .debug_selector("db-open")
            .on_click(move |_, _, cx| model.update(cx, DbmanagerModel::open))
            .tag("db-open")
    };
    let reload = is_open.then(|| {
        let model = model.clone();
        button("db-reload", text::RELOAD)
            .disabled(props.saving)
            .tooltip(text::RELOAD_TOOLTIP)
            .reason(props.saving.then_some(text::REASON_SAVING))
            .shortcut(fm_ui::text::key_hint(text::RELOAD_KEYS))
            .debug_selector("db-reload")
            .on_click(move |_, _, cx| model.update(cx, DbmanagerModel::reload))
            .tag("db-reload")
    });
    let close = is_open.then(|| {
        let model = model.clone();
        button("db-close", text::CLOSE)
            .tooltip(text::CLOSE_TOOLTIP)
            .debug_selector("db-close")
            .on_click(move |_, _, cx| model.update(cx, DbmanagerModel::close_database))
            .tag("db-close")
    });
    let edit_config = props.can_edit_config.then(|| edit_config_button(model));
    let help = {
        let model = model.clone();
        ShortcutsHelp::new("db-shortcuts", shortcuts::rows(props.can_edit_config)).on_open_change(
            move |open, _window: &mut gpui::Window, cx: &mut gpui::App| {
                model.update(cx, |m, cx| m.set_shortcuts_open(open, cx));
            },
        )
    };

    let mut title = v_flex()
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .flex_basis(px(TITLE_BASIS))
        .min_w_0()
        .gap(px(SPACE_1));
    match (props.open, props.snapshot) {
        (Some(slot), Some(s)) => {
            title = title
                .child(h1(text::file_name(&slot.display).to_owned()))
                .child(mono_small_muted(slot.display.clone()))
                .child(config_line(s));
            let mut notes = h_flex().flex_wrap().items_center().gap(px(SPACE_2));
            let mut any = false;
            if s.read_only_reason.is_some() {
                any = true;
                notes = notes.child(tag(text::READ_ONLY, Some(IconName::Lock)));
            }
            if let Some(path) = &s.backup_path {
                any = true;
                notes = notes.child(backup_line(path));
            }
            if any {
                title = title.child(notes);
            }
        }
        _ => title = title.child(h1(text::TITLE)),
    }

    h_flex()
        .flex_wrap()
        .items_start()
        .justify_between()
        .gap_x(px(SPACE_4))
        .gap_y(px(SPACE_2))
        .child(title)
        .child(
            h_flex()
                .flex_wrap()
                .gap(px(SPACE_2))
                .child(open_button)
                .child(recent_menu(model, recent))
                .children(reload)
                .children(close)
                .children(edit_config)
                .child(help),
        )
        .debug_selector(|| "db-header".to_string())
        .tag("db-header")
}
