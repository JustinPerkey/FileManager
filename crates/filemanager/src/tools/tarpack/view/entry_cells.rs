//! The entry table's cells: one function per column, each over
//! one [`SessionEntry`].
//!
//! The copy is in `tools/tarpack/text.rs`.

use fm_tarpack::session::SessionEntry;
use fm_tarpack::sources::EntryStatus;
use gpui::prelude::*;
use gpui::{
    div, px, relative, AnyElement, App, Entity, FocusHandle, Font, Pixels, SharedString, Window,
};
use gpui_component::{h_flex, v_flex};

use crate::tools::tarpack::model::TarpackModel;
use crate::tools::tarpack::text::{
    self, BROWSE, CLEAR, CLEAR_TIP, EOL_MARKER, EOL_NAME, EOL_TIP, MISSING, NOT_FOUND, NO_FILE,
    READY, UNASSIGNED,
};
use fm_ui::fonts::mono_family;
use fm_ui::theme::tokens::{FONT_SIZE_MD, LINE_HEIGHT, RADIUS, REM, SPACE_1};
use fm_ui::theme::{palette, Palette};
use fm_ui::widgets::button::tooltip_view;
use fm_ui::widgets::{button, status, tabular, IconName, MiddlePath, StatusTone};

// ---- the cells ----

/// The width of one mono character at the body size.
pub(super) fn mono_advance(window: &Window, cx: &App) -> Pixels {
    let style = window.text_style();
    let font = Font {
        family: mono_family(cx),
        ..style.font()
    };
    let font_id = window.text_system().resolve_font(&font);
    window
        .text_system()
        .em_advance(font_id, px(FONT_SIZE_MD * REM))
        .unwrap_or(px(0.0))
}

/// The base of a cell's content: body size, 1.4 line height, full width.
fn cell() -> gpui::Div {
    div()
        .w_full()
        .min_w_0()
        .text_size(px(FONT_SIZE_MD * REM))
        .line_height(relative(LINE_HEIGHT))
}

/// Status: icon and word, never colour alone.
pub fn status_cell(entry: &SessionEntry) -> AnyElement {
    let (tone, icon, word) = status_parts(entry.status);
    cell().child(status(tone, icon, word)).into_any_element()
}

/// The tone, icon and word of a status.
#[must_use]
pub fn status_parts(s: EntryStatus) -> (StatusTone, IconName, &'static str) {
    match s {
        EntryStatus::Ready => (StatusTone::Ok, IconName::CheckCircle, READY),
        EntryStatus::Missing => (StatusTone::Danger, IconName::XCircle, MISSING),
        EntryStatus::Unassigned => (StatusTone::Muted, IconName::Circle, UNASSIGNED),
    }
}

/// The `CRLF -> LF` marker.
fn eol_marker(row: usize, p: &Palette, cx: &App) -> AnyElement {
    div()
        .id(("tarpack-eol", row))
        .flex_none()
        .px(px(SPACE_1))
        .whitespace_nowrap()
        .font_family(mono_family(cx))
        .text_color(p.text_muted)
        .bg(p.surface_sunken)
        .border_1()
        .border_color(p.border)
        .rounded(px(RADIUS))
        .aria_label(EOL_NAME)
        .debug_selector(move || format!("tarpack-eol-{row}"))
        .tooltip(tooltip_view(EOL_TIP.into()))
        .child(EOL_MARKER)
        .into_any_element()
}

/// File: the name, then the marker when the entry converts line endings.
pub fn file_cell(entry: &SessionEntry, row: usize, cx: &App) -> AnyElement {
    let p = palette(cx);
    h_flex()
        .w_full()
        .min_w_0()
        .flex_wrap()
        .items_start()
        .gap_x(px(SPACE_1))
        .text_size(px(FONT_SIZE_MD * REM))
        .line_height(relative(LINE_HEIGHT))
        .child(
            div()
                .min_w_0()
                .line_clamp(2)
                .child(entry.view.source.clone()),
        )
        .when(entry.view.normalize_eol, |r| {
            r.child(eol_marker(row, p, cx))
        })
        .into_any_element()
}

/// Windows location: the assigned path cut in the middle, `none` when
/// unassigned, and the missing note on the second line. `width` is the
/// column's inner width, so the cut is the same on every frame.
pub fn windows_cell(entry: &SessionEntry, row: usize, width: Pixels, cx: &App) -> AnyElement {
    let p = palette(cx);
    let col = v_flex()
        .w_full()
        .min_w_0()
        .debug_selector(move || format!("tarpack-windows-cell-{row}"));
    match &entry.assigned {
        None => col
            .child(cell().text_color(p.text_muted).child(NO_FILE))
            .into_any_element(),
        Some(path) => col
            .child(
                cell().child(
                    MiddlePath::new(path.clone())
                        .id(("tarpack-windows-path", row))
                        .width(width)
                        .probe_tag(format!("tarpack-windows-text-{row}")),
                ),
            )
            .when(entry.status == EntryStatus::Missing, |c| {
                c.child(cell().text_color(p.danger).child(NOT_FOUND))
            })
            .into_any_element(),
    }
}

/// Linux target: mono, up to two lines, the middle cut out of a longer path
/// (the whole path is its tooltip).
pub fn target_cell(
    entry: &SessionEntry,
    row: usize,
    width: Pixels,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let advance = mono_advance(window, cx);
    let shown = target_shown(&entry.view.target_path, width, advance);
    let truncated = shown != entry.view.target_path;
    let base = cell()
        .id(("tarpack-target", row))
        .font_family(mono_family(cx))
        .whitespace_normal()
        .line_clamp(2);
    if truncated {
        base.tooltip(tooltip_view(entry.view.target_path.clone().into()))
            .child(shown)
            .into_any_element()
    } else {
        base.child(shown).into_any_element()
    }
}

/// The path as drawn in a cell `width` wide: whole while it fits two lines,
/// else cut in the middle.
#[must_use]
pub fn target_shown(path: &str, width: Pixels, advance: Pixels) -> String {
    if advance <= px(0.0) {
        return path.to_string();
    }
    let per_line = (width / advance).floor().max(0.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a width in characters, clamped at zero"
    )]
    let per_line = per_line as usize;
    // Two lines, less one character of slack each for where a wrap falls.
    let max = (per_line * 2).saturating_sub(2);
    fm_ui::widgets::middle_truncate(path, max)
}

/// Mode: symbolic on the first line, octal muted on the second.
pub fn mode_cell(entry: &SessionEntry, cx: &App) -> AnyElement {
    let p = palette(cx);
    let mono = mono_family(cx);
    v_flex()
        .w_full()
        .child(
            cell()
                .font_family(mono.clone())
                .whitespace_nowrap()
                .child(entry.view.mode_text.clone()),
        )
        .child(tabular(
            cell()
                .font_family(mono)
                .whitespace_nowrap()
                .text_color(p.text_muted)
                .child(entry.view.mode.clone()),
        ))
        .into_any_element()
}

/// Owner: wraps within two lines.
pub fn owner_cell(entry: &SessionEntry) -> AnyElement {
    cell()
        .whitespace_normal()
        .line_clamp(2)
        .child(entry.view.owner.clone())
        .into_any_element()
}

/// What the actions need beyond the entry.
pub struct Actions<'a> {
    pub model: &'a Entity<TarpackModel>,
    /// The table's focus handle: Clear leaves focus there.
    pub focus: &'a FocusHandle,
    pub building: bool,
}

/// The accessible name of Browse.
#[must_use]
pub fn browse_name(entry: &SessionEntry) -> SharedString {
    text::browse_name(&entry.view.target_path).into()
}

/// The accessible name of Clear.
#[must_use]
pub fn clear_name(entry: &SessionEntry) -> SharedString {
    text::clear_name(&entry.view.target_path).into()
}

/// Actions: quiet Browse, and quiet Clear when a file is assigned. Neither is
/// a Tab stop; the table's Enter and Delete do the same.
pub fn actions_cell(entry: &SessionEntry, row: usize, a: &Actions) -> AnyElement {
    let id = entry.view.id.clone();
    let browse = {
        let model = a.model.clone();
        let id = id.clone();
        button(("tarpack-browse", row), BROWSE)
            .quiet()
            .tab_stop(false)
            .accessible_name(browse_name(entry))
            .tooltip(text::browse_tip(&entry.view.source))
            .shortcut(fm_ui::text::key_hint(text::BROWSE_KEYS))
            .reason(a.building.then_some(text::REASON_BUILDING))
            .disabled(a.building)
            .debug_selector(format!("tarpack-browse-{row}"))
            .on_click(move |_, _, cx| model.update(cx, |m, cx| m.browse(&id, cx)))
            .tag(format!("tarpack-browse-{row}"))
    };
    let clear = (entry.assigned.is_some()).then(|| {
        let model = a.model.clone();
        let focus = a.focus.clone();
        button(("tarpack-clear", row), CLEAR)
            .quiet()
            .tab_stop(false)
            .accessible_name(clear_name(entry))
            .tooltip(CLEAR_TIP)
            .shortcut(fm_ui::text::key_hint(text::CLEAR_KEYS))
            .reason(a.building.then_some(text::REASON_BUILDING))
            .disabled(a.building)
            .debug_selector(format!("tarpack-clear-{row}"))
            .on_click(move |_, window, cx| {
                // The button is about to leave the row: focus goes to the table
                // first, so it is not lost.
                focus.focus(window, cx);
                model.update(cx, |m, cx| m.clear(&id, cx));
            })
            .tag(format!("tarpack-clear-{row}"))
    });
    h_flex()
        .gap(px(SPACE_1))
        .items_start()
        .child(browse)
        .children(clear)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_words_icons_and_tones() {
        use StatusTone as T;
        assert_eq!(
            status_parts(EntryStatus::Ready),
            (T::Ok, IconName::CheckCircle, "Ready")
        );
        assert_eq!(
            status_parts(EntryStatus::Missing),
            (T::Danger, IconName::XCircle, "Missing")
        );
        assert_eq!(
            status_parts(EntryStatus::Unassigned),
            (T::Muted, IconName::Circle, "Unassigned")
        );
    }

    #[test]
    fn target_path_is_cut_only_when_two_lines_cannot_hold_it() {
        let path = "/opt/gateway/bin/gateway";
        // 24 characters: fits two lines of 20.
        assert_eq!(target_shown(path, px(160.0), px(8.0)), path);
        let long = format!("/srv/{}/gateway.conf", "d".repeat(100));
        let shown = target_shown(&long, px(160.0), px(8.0));
        assert_eq!(shown.chars().count(), 38);
        assert!(shown.starts_with("/srv/"), "{shown}");
        assert!(shown.ends_with("/gateway.conf"), "{shown}");
        // No usable advance: the whole path (the cell clips it).
        assert_eq!(target_shown(&long, px(160.0), px(0.0)), long);
    }
}
