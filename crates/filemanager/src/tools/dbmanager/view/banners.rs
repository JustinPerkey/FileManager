//! The banners under the header, in a fixed order: a command error (a busy
//! save, with Try again, is one), the config failed closed, the config
//! changed on disk, the database structure changed (Reload), a read-only
//! database, the state warning and the model's notice.

use fm_dbmanager::config::ConfigStatus;
use fm_dbmanager::tool::{DbmanagerErrorKind, DbmanagerSnapshot};
use gpui::prelude::*;
use gpui::{div, px, Entity, FocusHandle, IntoElement, SharedString};
use gpui_component::v_flex;

use super::DbmanagerView;
use crate::tools::dbmanager::model::{DbmanagerModel, ViewError};
use crate::tools::dbmanager::text;
use fm_ui::probe::Tag as _;
use fm_ui::theme::tokens::SPACE_2;
use fm_ui::widgets::{button, Banner, Tone};

/// One banner, named for the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Error,
    /// A save was refused as busy and can be sent again.
    Busy,
    ConfigFailedClosed,
    ConfigChanged,
    /// The database structure changed under a save: Reload.
    SchemaChanged,
    ReadOnlyDatabase,
    StateWarning,
    /// The model's notice (backup, config reloaded, ...).
    Notice,
}

/// What the command error is, for the banner it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    None,
    /// Any other error: the plain error banner.
    Other,
    Busy,
    SchemaChanged,
}

impl Failure {
    /// The model's current error.
    #[must_use]
    pub fn of(state: &DbmanagerModel) -> Self {
        match state.error() {
            None => Self::None,
            Some(ViewError::Dbmanager { error, .. }) => match error.kind {
                DbmanagerErrorKind::Busy if state.can_try_again() => Self::Busy,
                DbmanagerErrorKind::SchemaChanged => Self::SchemaChanged,
                _ => Self::Other,
            },
            Some(_) => Self::Other,
        }
    }
}

/// What the view remembers having dismissed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dismissed<'a> {
    /// The state warning's text, when dismissed.
    pub state_warning: Option<&'a str>,
}

/// The banners to show, in the fixed order, for the kind of error and
/// whether the model has a notice.
#[must_use]
pub fn plan_with(
    failure: Failure,
    has_notice: bool,
    snapshot: Option<&DbmanagerSnapshot>,
    dismissed: Dismissed,
) -> Vec<Kind> {
    let mut kinds = Vec::new();
    match failure {
        Failure::None | Failure::SchemaChanged => {}
        Failure::Other => kinds.push(Kind::Error),
        Failure::Busy => kinds.push(Kind::Busy),
    }
    if let Some(s) = snapshot {
        snapshot_kinds(&mut kinds, s, failure, dismissed);
    } else if failure == Failure::SchemaChanged {
        kinds.push(Kind::SchemaChanged);
    }
    if has_notice {
        kinds.push(Kind::Notice);
    }
    kinds
}

fn snapshot_kinds(
    kinds: &mut Vec<Kind>,
    s: &DbmanagerSnapshot,
    failure: Failure,
    dismissed: Dismissed,
) {
    if s.config_fail_closed.is_some() || s.config.status == ConfigStatus::FailClosed {
        kinds.push(Kind::ConfigFailedClosed);
    }
    if s.config_changed {
        kinds.push(Kind::ConfigChanged);
    }
    if failure == Failure::SchemaChanged {
        kinds.push(Kind::SchemaChanged);
    }
    if s.open && s.read_only_reason.is_some() {
        kinds.push(Kind::ReadOnlyDatabase);
    }
    if let Some(warning) = &s.state_warning {
        if dismissed.state_warning != Some(warning.as_str()) {
            kinds.push(Kind::StateWarning);
        }
    }
}

/// The banners, 8 px apart; `None` when there is none.
pub fn banners(
    view: &Entity<DbmanagerView>,
    model: &Entity<DbmanagerModel>,
    state: &DbmanagerModel,
    dismissed: Dismissed,
    error_focus: &FocusHandle,
    can_edit_config: bool,
) -> Option<impl IntoElement> {
    let snapshot = state.snapshot();
    let failure = Failure::of(state);
    // The model drops a plain "The config was reloaded." notice when the
    // reload ended in fail-closed (that banner replaces it); a notice that
    // reports dropped or discarded changes stays.
    let has_notice = state.notice().is_some();
    let kinds = plan_with(failure, has_notice, snapshot, dismissed);
    if kinds.is_empty() {
        return None;
    }
    let mut column = v_flex().w_full().gap(px(SPACE_2));
    for kind in kinds {
        column = column.child(match kind {
            Kind::Error => error(model, state, error_focus, Tone::Error, None).into_any_element(),
            Kind::Busy => {
                let retry = model.clone();
                let action = button("db-busy-try-again", text::TRY_AGAIN)
                    .tooltip(text::BUSY_RETRY_TOOLTIP)
                    .debug_selector("db-busy-try-again")
                    .on_click(move |_, _, cx| {
                        retry.update(cx, DbmanagerModel::try_again);
                    })
                    .tag("db-busy-try-again");
                error(
                    model,
                    state,
                    error_focus,
                    Tone::Warn,
                    Some(action.into_any_element()),
                )
                .into_any_element()
            }
            Kind::SchemaChanged => {
                let reload = model.clone();
                let action = button("db-schema-reload", text::RELOAD)
                    .tooltip(text::SCHEMA_RELOAD_TOOLTIP)
                    .debug_selector("db-schema-reload")
                    .on_click(move |_, _, cx| {
                        reload.update(cx, DbmanagerModel::reload);
                    })
                    .tag("db-schema-reload");
                error(
                    model,
                    state,
                    error_focus,
                    Tone::Warn,
                    Some(action.into_any_element()),
                )
                .into_any_element()
            }
            Kind::Notice => notice(model, state).into_any_element(),
            Kind::ConfigFailedClosed => config_closed(model, snapshot, can_edit_config),
            Kind::ConfigChanged => {
                let model = model.clone();
                wrap(
                    "db-banner-config-changed",
                    Banner::new(Tone::Warn, text::CONFIG_CHANGED)
                        .id("db-config-changed-banner")
                        .action(
                            button("db-config-changed-reload", text::RELOAD)
                                .tooltip(text::CONFIG_RELOAD_TOOLTIP)
                                .debug_selector("db-config-changed-reload")
                                .on_click(move |_, _, cx| {
                                    model.update(cx, DbmanagerModel::reload);
                                })
                                .tag("db-config-changed-reload"),
                        ),
                )
            }
            Kind::ReadOnlyDatabase => {
                let reason = snapshot
                    .and_then(|s| s.read_only_reason.as_deref())
                    .unwrap_or_default();
                wrap(
                    "db-banner-read-only",
                    Banner::new(Tone::Warn, text::database_read_only(reason))
                        .id("db-read-only-banner"),
                )
            }
            Kind::StateWarning => {
                let warning = snapshot
                    .and_then(|s| s.state_warning.clone())
                    .unwrap_or_default();
                let view = view.clone();
                let remembered = warning.clone();
                wrap(
                    "db-banner-state-warning",
                    Banner::new(Tone::Warn, warning)
                        .id("db-state-warning-banner")
                        .dismiss(move |_, cx| {
                            let remembered = remembered.clone();
                            view.update(cx, |v, cx| {
                                v.state_warning_dismissed = Some(remembered);
                                cx.notify();
                            });
                        }),
                )
            }
        });
    }
    Some(column)
}

/// The config-failed-closed banner; in developer mode it offers Edit config.
fn config_closed(
    model: &Entity<DbmanagerModel>,
    snapshot: Option<&DbmanagerSnapshot>,
    can_edit_config: bool,
) -> gpui::AnyElement {
    let notice = snapshot.and_then(text::config_notice).unwrap_or_default();
    let edit = model.clone();
    let banner = Banner::new(Tone::Error, notice).id("db-config-closed-banner");
    let banner = if can_edit_config {
        banner.action(
            button("db-config-closed-edit", text::EDIT_CONFIG)
                .tooltip(text::EDIT_CONFIG_TOOLTIP)
                .shortcut(fm_ui::text::key_hint(text::EDIT_CONFIG_KEYS))
                .debug_selector("db-config-closed-edit")
                .on_click(move |_, _, cx| {
                    edit.update(cx, DbmanagerModel::edit_config);
                })
                .tag("db-config-closed-edit"),
        )
    } else {
        banner
    };
    wrap("db-banner-config-closed", banner)
}

fn wrap(name: &'static str, banner: Banner) -> gpui::AnyElement {
    div()
        .child(banner)
        .debug_selector(move || name.to_string())
        .into_any_element()
}

/// As [`wrap`], tagged for the harness.
fn wrap_tagged(name: &'static str, banner: Banner) -> gpui::AnyElement {
    div()
        .child(banner)
        .debug_selector(move || name.to_string())
        .tag(name)
        .into_any_element()
}

/// The model's notice: Info, dismissible, until the user dismisses it.
fn notice(model: &Entity<DbmanagerModel>, state: &DbmanagerModel) -> impl IntoElement {
    let Some(notice) = state.notice() else {
        return div().into_any_element();
    };
    let dismiss = model.clone();
    wrap_tagged(
        "db-notice",
        Banner::new(Tone::Info, notice.sentence())
            .path(notice.path().map(str::to_owned))
            .id("db-notice-banner")
            .dismiss(move |_, cx| dismiss.update(cx, DbmanagerModel::dismiss_notice)),
    )
}

/// The command error: Details, dismissible, a new banner for each generation.
/// `action` is the button a busy or schema-changed banner offers.
fn error(
    model: &Entity<DbmanagerModel>,
    state: &DbmanagerModel,
    focus: &FocusHandle,
    tone: Tone,
    action: Option<gpui::AnyElement>,
) -> impl IntoElement {
    let Some(error) = state.error() else {
        return div().into_any_element();
    };
    let dismiss = model.clone();
    let detail = error.detail();
    let banner = Banner::new(tone, error.copy())
        .id(SharedString::from(format!(
            "db-error-{}",
            state.error_generation()
        )))
        .dismiss(move |_, cx| dismiss.update(cx, DbmanagerModel::dismiss_error));
    let banner = if detail.is_empty() {
        banner
    } else {
        banner.details(detail.to_string())
    };
    let banner = match action {
        Some(action) => banner.action(action),
        None => banner,
    };
    div()
        .id("db-error-focus")
        .track_focus(focus)
        .child(banner)
        .debug_selector(|| "db-error".to_string())
        .tag("db-error")
        .into_any_element()
}
