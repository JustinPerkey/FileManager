//! The config problems panel: a summary that opens onto one row per
//! diagnostic.

use fm_dbmanager::config::DiagnosticSeverity;
use fm_dbmanager::tool::DbmanagerSnapshot;
use gpui::prelude::*;
use gpui::{div, px, App, Entity, FocusHandle, IntoElement};
use gpui_component::{h_flex, v_flex};

use super::DbmanagerView;
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{RADIUS, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::{mono_small_muted, small};
use fm_ui::widgets::{icon, Disclosure, IconName};

/// The summary's tone icon: the worst severity's, `x-circle` in `danger` when
/// there are errors, else `alert-triangle` in `warn`.
pub(super) fn summary_tone<C: Copy>(error_count: usize, danger: C, warn: C) -> (IconName, C) {
    if error_count > 0 {
        (IconName::XCircle, danger)
    } else {
        (IconName::AlertTriangle, warn)
    }
}

/// The panel; `None` when the config has no problems to show.
pub fn config_problems(
    view: &Entity<DbmanagerView>,
    s: &DbmanagerSnapshot,
    open: bool,
    focus: &FocusHandle,
    cx: &App,
) -> Option<impl IntoElement> {
    if s.diagnostics.is_empty() {
        return None;
    }
    let p = *palette(cx);
    let tone_icon = summary_tone(s.error_count, p.danger, p.warn);
    let toggle = {
        let view = view.clone();
        Disclosure::new(
            "db-config-problems-toggle",
            text::problems_summary(s.error_count, s.warning_count),
        )
        .tooltip_what(text::PROBLEMS_WHAT)
        .tag("db-config-problems-toggle")
        .open(open)
        .track_focus(focus)
        .debug_selector("db-config-problems-toggle")
        .on_toggle(move |_, _, cx| {
            view.update(cx, |v, cx| {
                v.problems_open = !v.problems_open;
                cx.notify();
            });
        })
    };
    let rows = open.then(|| {
        v_flex()
            .gap(px(SPACE_1))
            .px(px(SPACE_3))
            .children(s.diagnostics.iter().enumerate().map(|(i, d)| {
                let (name, word, tone) = match d.severity {
                    DiagnosticSeverity::Error => {
                        (IconName::XCircle, text::SEVERITY_ERROR, p.danger)
                    }
                    DiagnosticSeverity::Warning => {
                        (IconName::AlertTriangle, text::SEVERITY_WARNING, p.warn)
                    }
                };
                let position = text::position(d);
                h_flex()
                    .id(("db-config-problem", i))
                    .flex_wrap()
                    .items_baseline()
                    .gap_x(px(SPACE_2))
                    .child(
                        h_flex()
                            .gap(px(SPACE_1))
                            .items_center()
                            .flex_none()
                            .child(icon(name).text_color(tone))
                            .child(small(word)),
                    )
                    .when(!position.is_empty(), |row| {
                        row.child(mono_small_muted(position))
                    })
                    .child(div().min_w_0().child(small(d.message.clone())))
                    .debug_selector(move || format!("db-config-problem-{i}"))
                    .tag(format!("db-config-problem-{i}"))
            }))
    });
    Some(
        v_flex()
            .items_start()
            .gap(px(SPACE_1))
            .px(px(SPACE_3))
            .py(px(SPACE_2))
            .bg(p.surface)
            .border_1()
            .border_color(p.border)
            .rounded(px(RADIUS))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(SPACE_1))
                    .child(
                        div()
                            .child(icon(tone_icon.0).text_color(tone_icon.1))
                            .debug_selector(|| "db-config-problems-tone".to_string())
                            .tag("db-config-problems-tone"),
                    )
                    .child(toggle),
            )
            .children(rows)
            .debug_selector(|| "db-config-problems".to_string())
            .tag("db-config-problems"),
    )
}
