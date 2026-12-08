//! The steps: one row each, ruled above and below, with the number, title,
//! description, status and Run button, and under it the step's result: the
//! summary, the problems, the not-listed line, the report row and the report
//! error banner.

use fm_pipeline::session::{PipelineErrorKind, PipelineSession, StepReport, StepView};
use gpui::prelude::*;
use gpui::{div, px, Context, ElementId, Role, SharedString};
use gpui_component::{h_flex, v_flex};

use super::{index, PipelineView};
use crate::tools::pipeline::model::{PipelineModel, StepStatus, ViewError};
use crate::tools::pipeline::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::tokens::{
    FONT_SIZE_MD, RADIUS, REM, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
};
use fm_ui::theme::Palette;
use fm_ui::widgets::{
    body, button, h2, mono, mono_small_muted, muted, small_muted, status, step_number, Banner,
    Disclosure, IconName, StatusTone, Tone,
};

/// The width of the status column (9rem): every row's status starts at the
/// same x. The widest word, "Not implemented", with its icon, is about 125 px.
pub(super) const STATUS_WIDTH: f32 = 144.0;
/// The width of the Run column (7rem). The widest label is the busy "Running…"
/// (the spinner, its 4 px gap, the word at body size, 12 px padding and the
/// 1 px border on each side), about 105 px, rounded up to a multiple of 8. The
/// button fills it, so the five buttons are one width.
pub(super) const RUN_WIDTH: f32 = 112.0;
/// The least width of the title and description before the status wraps (16rem).
const TEXT_BASIS: f32 = 256.0;
/// Width of the focus ring around a row.
const RING: f32 = 2.0;

/// The tone and icon of a status.
fn tone(status: StepStatus) -> (StatusTone, IconName) {
    match status {
        StepStatus::Passed => (StatusTone::Ok, IconName::CheckCircle),
        StepStatus::Problems(_) => (StatusTone::Danger, IconName::AlertTriangle),
        StepStatus::NotImplemented => (StatusTone::Warn, IconName::Info),
        StepStatus::Failed => (StatusTone::Danger, IconName::XCircle),
        StepStatus::Running | StepStatus::Waiting | StepStatus::NotRun => {
            (StatusTone::Muted, IconName::Circle)
        }
    }
}

pub(super) fn steps(
    view: &PipelineView,
    model: &PipelineModel,
    session: &PipelineSession,
    p: &Palette,
    cx: &Context<PipelineView>,
) -> impl IntoElement {
    let rows: Vec<_> = session
        .steps
        .iter()
        .enumerate()
        .map(|(i, step)| row(view, model, session, i, step, p, cx))
        .collect();
    v_flex()
        .id("pipeline-steps")
        .role(Role::List)
        .aria_label(text::STEPS_LABEL)
        .border_t_1()
        .border_color(p.border)
        .children(rows)
}

fn row(
    view: &PipelineView,
    model: &PipelineModel,
    session: &PipelineSession,
    i: usize,
    step: &StepView,
    p: &Palette,
    cx: &Context<PipelineView>,
) -> impl IntoElement {
    let copy = text::step_copy(step.id);
    let n = i + 1;
    let locked = !step.unlocked;
    let status_now = model.step_status(step.id);
    let running = model.running() == Some(step.id);
    let (status_tone, status_icon) = tone(status_now);
    let lock_reason = lock_reason(session, i);
    let lock = lock_reason.clone().map(|line| {
        div()
            .mt(px(SPACE_1))
            .child(small_muted(line))
            .debug_selector(move || format!("pipeline-lock-{n}"))
            .tag(format!("pipeline-lock-{n}"))
    });
    let run_label = if running {
        text::RUNNING
    } else if copy.confirm.is_some() {
        text::RUN_ASKS
    } else {
        text::RUN
    };
    let on_run = view.model.clone();
    let id = step.id;
    let run = button(("pipeline-run", n), run_label)
        .tooltip(text::run_tooltip(id))
        .accessible_name(text::run_aria(id))
        .reason(
            lock_reason
                .clone()
                .or_else(|| model.run_reason().map(str::to_string)),
        )
        .busy(running)
        .disabled(locked || !model.can_run())
        .debug_selector(format!("pipeline-run-{n}"))
        .on_click(move |_, _, cx| {
            on_run.update(cx, |m, cx| m.request_step(id, cx));
        })
        .tag(format!("pipeline-run-{n}"));

    let cluster = cluster(n, status_tone, status_icon, status_now, run);
    let head = h_flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .items_center()
        .gap_x(px(SPACE_3))
        .gap_y(px(SPACE_2))
        .child(
            v_flex()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .flex_basis(px(TEXT_BASIS))
                .min_w_0()
                .child(h2(copy.title))
                .child(muted(copy.description))
                .children(lock)
                .debug_selector(move || format!("pipeline-text-{n}")),
        )
        .child(cluster);
    let head = h_flex()
        .items_center()
        .gap_x(px(SPACE_3))
        .child(step_number(n))
        .child(head);

    let result = result(view, model, step, i, p, cx);
    let name: SharedString = format!("pipeline-step-{n}").into();
    let focus_name = name.clone();
    div()
        .border_b_1()
        .border_color(p.border)
        .child(
            v_flex()
                .id(ElementId::from(focus_name))
                .role(Role::ListItem)
                .aria_label(copy.title)
                .track_focus(&view.rows[index(step.id)])
                // The ring is a transparent border until focused, inset so a
                // row's content does not move.
                .mx(px(-RING))
                .px(px(RING))
                .py(px(SPACE_3 - RING))
                .gap(px(SPACE_2))
                .border_2()
                .border_color(gpui::transparent_black())
                .rounded(px(RADIUS))
                .focus(|style| style.border_color(p.focus_ring))
                .child(head)
                .children(result),
        )
        .debug_selector({
            let name = name.to_string();
            move || name
        })
        .tag(name)
}

/// The status and Run form one cluster that wraps as a unit, under the text
/// and starting at its x, never under the number.
fn cluster(
    n: usize,
    status_tone: StatusTone,
    status_icon: IconName,
    status_now: StepStatus,
    run: impl IntoElement,
) -> impl IntoElement {
    h_flex()
        .flex_none()
        .items_center()
        .gap_x(px(SPACE_3))
        .child(
            div()
                .flex_none()
                .w(px(STATUS_WIDTH))
                .text_size(px(FONT_SIZE_MD * REM))
                .child(status(
                    status_tone,
                    status_icon,
                    text::status_label(status_now),
                ))
                .debug_selector(move || format!("pipeline-status-{n}"))
                .tag(format!("pipeline-status-{n}")),
        )
        // A column cell: its child stretches to the cell's width.
        .child(v_flex().flex_none().w(px(RUN_WIDTH)).child(run))
}

/// Why a locked step's Run is inert: the step before it must pass first.
fn lock_reason(session: &PipelineSession, i: usize) -> Option<String> {
    let step = &session.steps[i];
    let before = i.checked_sub(1)?;
    (!step.unlocked).then(|| text::runs_after(session.steps[before].id))
}

/// The report or the error of a step that has run, indented under the number.
fn result(
    view: &PipelineView,
    model: &PipelineModel,
    step: &StepView,
    i: usize,
    p: &Palette,
    cx: &Context<PipelineView>,
) -> Option<impl IntoElement> {
    let indent = SPACE_5 + SPACE_3;
    if let Some(report) = &step.report {
        let issues = (!report.issues.is_empty()).then(|| issues_list(step, report, i));
        let n = i + 1;
        let not_listed = (report.unlisted > 0).then(|| {
            div()
                .pl(px(SPACE_4))
                .child(muted(text::not_listed(report.unlisted)))
                .debug_selector(move || format!("pipeline-not-listed-{n}"))
                .tag(format!("pipeline-not-listed-{n}"))
        });
        let report_row = model
            .report_path(step.id)
            .map(|path| report_row(view, step, i, path, cx));
        let banner = report_error(view, model, step, n, cx);
        return Some(
            v_flex()
                .gap(px(SPACE_1))
                .pl(px(indent))
                .children((!report.summary.is_empty()).then(|| body(report.summary.clone())))
                .children(issues)
                .children(not_listed)
                .children(report_row)
                .children(banner)
                .into_any_element(),
        );
    }
    let error = step.error.as_ref()?;
    let not_implemented = error.kind == PipelineErrorKind::StepNotImplemented;
    let message = if not_implemented {
        muted(text::error_message(error.kind))
    } else {
        body(text::error_message(error.kind)).text_color(p.danger)
    };
    let details = (error.kind == PipelineErrorKind::StepFailed).then(|| {
        let this = cx.entity();
        Disclosure::new(("pipeline-details", i), text::DETAILS)
            .tooltip_what(fm_ui::text::DETAILS_WHAT)
            .tag(format!("pipeline-details-{}", i + 1))
            .debug_selector(format!("pipeline-details-{}", i + 1))
            .open(view.details[i])
            .on_toggle(move |open, _, cx| {
                this.update(cx, |view, cx| {
                    view.details[i] = open;
                    cx.notify();
                });
            })
            .child(mono_small_muted(error.message.clone()))
    });
    Some(
        v_flex()
            .gap(px(SPACE_1))
            .pl(px(indent))
            .child(message)
            .children(details)
            .into_any_element(),
    )
}

/// The problems of a step, one bullet each.
fn issues_list(step: &StepView, report: &StepReport, i: usize) -> impl IntoElement {
    let items: Vec<_> = report
        .issues
        .iter()
        .enumerate()
        .map(|(j, issue)| {
            h_flex()
                .id(("pipeline-issue", i * 1000 + j))
                .role(Role::ListItem)
                .items_start()
                .gap(px(SPACE_1))
                .child(body("•"))
                .child(
                    h_flex()
                        .flex_1()
                        .flex_wrap()
                        .min_w_0()
                        .debug_selector(move || format!("pipeline-issue-{}-{}", i + 1, j + 1))
                        .children(issue.subdirectory.as_ref().map(|name| {
                            div()
                                .debug_selector(move || {
                                    format!("pipeline-issue-{}-{}-name", i + 1, j + 1)
                                })
                                .child(mono(format!("{name}: ")))
                        }))
                        .child(div().min_w_0().child(body(issue.message.clone()))),
                )
        })
        .collect();
    v_flex()
        .id(("pipeline-issues", i))
        .debug_selector(move || format!("pipeline-issues-{}", i + 1))
        .role(Role::List)
        .aria_label(text::problems_aria(step.id))
        .pl(px(SPACE_4))
        .children(items)
        .tag(format!("pipeline-issues-{}", i + 1))
}

/// The refusal to open this step's report, drawn under the step it came from.
fn report_error(
    view: &PipelineView,
    model: &PipelineModel,
    step: &StepView,
    n: usize,
    cx: &Context<PipelineView>,
) -> Option<impl IntoElement> {
    match model.error() {
        Some(error @ ViewError::Open { .. }) if view.report_step == Some(step.id) => {
            let this = view.model.clone();
            let owner = cx.entity();
            Some(
                div()
                    .child(
                        Banner::new(Tone::Error, error.copy())
                            .id(("pipeline-report-error", model.error_generation()))
                            .details(error.detail().to_string())
                            .dismiss(move |_, cx| {
                                owner.update(cx, |v, _| v.report_step = None);
                                this.update(cx, PipelineModel::dismiss_error);
                            }),
                    )
                    .debug_selector(move || format!("pipeline-report-error-{n}"))
                    .tag(format!("pipeline-report-error-{n}")),
            )
        }
        _ => None,
    }
}

/// The report's name and its two actions. The name is display text only
/// (lossy when the path is not valid UTF-8).
fn report_row(
    view: &PipelineView,
    step: &StepView,
    i: usize,
    path: &std::path::Path,
    cx: &Context<PipelineView>,
) -> impl IntoElement {
    let n = i + 1;
    let id = step.id;
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let open = {
        let this = cx.entity();
        let model = view.model.clone();
        button(("pipeline-open-report", n), text::OPEN_REPORT)
            .tooltip(text::OPEN_REPORT_TOOLTIP)
            .track_focus(&view.report_focus[i][0])
            .debug_selector(format!("pipeline-open-report-{n}"))
            .on_click(move |_, _, cx| {
                this.update(cx, |v, _| v.report_step = Some(id));
                model.update(cx, |m, cx| m.open_report(id, cx));
            })
            .tag(format!("pipeline-open-report-{n}"))
    };
    let show = {
        let this = cx.entity();
        let model = view.model.clone();
        button(("pipeline-show-report", n), text::SHOW_REPORT)
            .icon(IconName::Folder)
            .tooltip(text::SHOW_REPORT_TOOLTIP)
            .track_focus(&view.report_focus[i][1])
            .debug_selector(format!("pipeline-show-report-{n}"))
            .on_click(move |_, _, cx| {
                this.update(cx, |v, _| v.report_step = Some(id));
                model.update(cx, |m, cx| m.reveal_report(id, cx));
            })
            .tag(format!("pipeline-show-report-{n}"))
    };
    h_flex()
        .flex_wrap()
        .items_center()
        .gap(px(SPACE_2))
        .child(body(text::report_label(&name)))
        .child(open)
        .child(show)
        .debug_selector(move || format!("pipeline-report-{n}"))
        .tag(format!("pipeline-report-{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_has_a_tone_and_icon() {
        assert_eq!(tone(StepStatus::Passed).1, IconName::CheckCircle);
        assert_eq!(
            tone(StepStatus::Problems(2)),
            (StatusTone::Danger, IconName::AlertTriangle)
        );
        assert_eq!(
            tone(StepStatus::Failed),
            (StatusTone::Danger, IconName::XCircle)
        );
        assert_eq!(
            tone(StepStatus::NotImplemented),
            (StatusTone::Warn, IconName::Info)
        );
        for s in [StepStatus::Running, StepStatus::Waiting, StepStatus::NotRun] {
            assert_eq!(tone(s), (StatusTone::Muted, IconName::Circle));
        }
    }
}
