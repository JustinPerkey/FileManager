//! The error summary of a refused save: above the fields, one quiet button per
//! issue that moves focus to that field's editor.

use fm_dbmanager::config::DurationUnit;
use gpui::prelude::*;
use gpui::{px, Entity, FocusHandle, Role, SharedString};
use gpui_component::{h_flex, v_flex};

use super::DbmanagerView;
use crate::tools::dbmanager::draft::Input;
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{RADIUS, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::body;
use fm_ui::widgets::{button, icon, IconName};

/// The summary's heading. `text.rs` has no constant for it yet (a gap the
/// backend implementer closes by moving this sentence there).
const HEADING: &str = "Nothing was saved. Fix the problems below and save again.";

/// One issue: the field it is on and the sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryItem {
    pub column: String,
    pub field: String,
    pub message: String,
}

impl SummaryItem {
    /// The button's label, "<Field>: <message>".
    #[must_use]
    pub fn line(&self) -> String {
        text::field_issue_line(&self.field, &self.message)
    }
}

/// Every issue shown now, in field order.
#[must_use]
pub fn read(model: &DbmanagerModel) -> Vec<SummaryItem> {
    let Some(draft) = model.draft() else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for (column, name, issues) in draft.summary() {
        let view = draft.field_view(&column);
        let ctx = text::IssueContext {
            reference: matches!(draft.input(&column), Some(Input::Reference(_))),
            link_level: false,
            unit: view.and_then(|f| f.rule.unit).map(DurationUnit::name),
            pattern_help: view.and_then(|f| f.help.as_deref()),
        };
        for issue in &issues {
            items.push(SummaryItem {
                column: column.clone(),
                field: name.clone(),
                message: text::issue_message(issue, &ctx),
            });
        }
    }
    items
}

/// The summary; focusable (the `ErrorSummary` focus hint lands on it).
pub fn error_summary(
    entity: &Entity<DbmanagerView>,
    items: &[SummaryItem],
    focus: &FocusHandle,
    cx: &gpui::App,
) -> impl IntoElement {
    let p = *palette(cx);
    let buttons = items.iter().enumerate().map(|(i, item)| {
        let (entity, column) = (entity.clone(), item.column.clone());
        let name = format!("db-summary-item-{i}");
        let selector = name.clone();
        div_item(
            button(SharedString::from(name.clone()), item.line())
                .quiet()
                .debug_selector(selector)
                .on_click(move |_, window, cx| {
                    entity.update(cx, |v, cx| v.focus_field(&column, window, cx));
                })
                .tag(name),
        )
    });
    v_flex()
        .id("db-error-summary")
        .role(Role::Group)
        .aria_label(HEADING)
        .track_focus(focus)
        .w_full()
        .items_start()
        .gap(px(SPACE_1))
        .px(px(SPACE_3))
        .py(px(SPACE_2))
        .bg(p.surface)
        .border_1()
        .border_color(p.danger)
        .rounded(px(RADIUS))
        .child(
            h_flex()
                .gap(px(SPACE_2))
                .items_start()
                .child(icon(IconName::XCircle).text_color(p.danger))
                .child(body(HEADING).font_weight(gpui::FontWeight::SEMIBOLD)),
        )
        .children(buttons)
        .debug_selector(|| "db-error-summary".to_string())
        .tag("db-error-summary")
}

fn div_item(button: impl IntoElement) -> impl IntoElement {
    gpui::div().child(button)
}
