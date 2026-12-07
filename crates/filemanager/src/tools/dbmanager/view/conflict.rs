//! The object conflict panel: another program changed the object after it was
//! opened. It lists the fields the user changed, what they typed and what is
//! stored now, and offers Re-apply my changes or Discard my changes.

use fm_dbmanager::rules::FieldKind;
use gpui::prelude::*;
use gpui::{div, px, Entity, FontWeight, Role};
use gpui_component::{h_flex, v_flex};

use super::DbmanagerView;
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{RADIUS, SPACE_1, SPACE_2, SPACE_3};
use fm_ui::widgets::text::{body, mono, small_muted};
use fm_ui::widgets::{button, icon, IconName};

/// One changed field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub column: String,
    pub field: String,
    pub yours: String,
    pub now: String,
    /// The field's values are data (numbers, durations): drawn in mono.
    pub mono: bool,
}

/// What the panel shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConflictData {
    pub message: String,
    pub rows: Vec<Row>,
    /// "N other fields changed too", when there are any.
    pub others: Option<String>,
}

impl ConflictData {
    /// The panel of the model's conflict; `None` when there is none.
    #[must_use]
    pub fn read(model: &DbmanagerModel) -> Option<Self> {
        let panel = model.conflict()?;
        let table = model.draft().and_then(|d| model.table_view(d.table()));
        let rows = panel
            .diff
            .fields
            .iter()
            .map(|f| Row {
                column: f.column.clone(),
                field: f.display_name.clone(),
                yours: text::conflict_yours(&f.yours),
                now: text::conflict_now(&f.now),
                mono: table
                    .and_then(|t| t.fields.iter().find(|v| v.column == f.column))
                    .is_some_and(|v| {
                        matches!(
                            v.kind,
                            FieldKind::Integer | FieldKind::Real | FieldKind::Duration
                        )
                    }),
            })
            .collect();
        Some(Self {
            message: text::conflict_title(&panel.label),
            rows,
            others: (panel.diff.others_changed > 0)
                .then(|| text::conflict_others(panel.diff.others_changed)),
        })
    }
}

/// The panel.
pub fn conflict_panel(
    entity: &Entity<DbmanagerView>,
    data: &ConflictData,
    cx: &gpui::App,
) -> impl IntoElement {
    let p = *palette(cx);
    let rows = data.rows.iter().map(|row| {
        let line = |t: String| {
            if row.mono {
                mono(t).into_any_element()
            } else {
                body(t).into_any_element()
            }
        };
        v_flex()
            .gap(px(SPACE_1))
            .child(body(row.field.clone()).font_weight(FontWeight::SEMIBOLD))
            .child(line(row.yours.clone()))
            .child(line(row.now.clone()))
            .debug_selector({
                let column = row.column.clone();
                move || format!("db-conflict-{column}")
            })
    });
    let reapply = {
        let entity = entity.clone();
        button("db-reapply", text::CONFLICT_REAPPLY)
            .primary()
            .tooltip(text::REAPPLY_TOOLTIP)
            .on_click(move |_, _, cx| {
                entity.update(cx, |v, cx| v.model.update(cx, DbmanagerModel::reapply));
            })
            .debug_selector("db-reapply")
            .tag("db-reapply")
    };
    let discard = {
        let entity = entity.clone();
        button("db-discard-mine", text::CONFLICT_DISCARD)
            .tooltip(text::DISCARD_MINE_TOOLTIP)
            .on_click(move |_, _, cx| {
                entity.update(cx, |v, cx| v.model.update(cx, DbmanagerModel::discard_mine));
            })
            .debug_selector("db-discard-mine")
            .tag("db-discard-mine")
    };
    v_flex()
        .id("db-conflict")
        .role(Role::Group)
        .aria_label(data.message.clone())
        .w_full()
        .gap(px(SPACE_2))
        .p(px(SPACE_3))
        .bg(p.surface)
        .border_1()
        .border_color(p.warn)
        .rounded(px(RADIUS))
        .child(
            h_flex()
                .gap(px(SPACE_2))
                .items_start()
                .child(icon(IconName::AlertTriangle).text_color(p.warn))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(body(data.message.clone()))
                        .debug_selector(|| "db-conflict-message".to_string()),
                ),
        )
        .children(rows)
        .children(data.others.clone().map(small_muted))
        .child(
            h_flex()
                .flex_wrap()
                .gap(px(SPACE_2))
                .child(reapply)
                .child(discard),
        )
        .debug_selector(|| "db-conflict".to_string())
        .tag("db-conflict")
}
