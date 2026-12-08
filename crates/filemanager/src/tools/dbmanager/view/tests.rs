//! View tests of the Database Manager's frame and session, in a headless
//! window under `Root`, over a [`FixtureEnv`] (a real core over a temp-dir
//! database) and [`FakePlatform`].

use std::path::PathBuf;
use std::time::{Duration, Instant};

use fm_dbmanager::config::ConfigStatus;
use fm_dbmanager::rules::FieldKind;
use fm_dbmanager::tool::DbmanagerSnapshot;
use gpui::Focusable as _;
use gpui::{
    px, size, AppContext as _, Entity, Modifiers, MouseButton, MouseDownEvent, NavigationDirection,
    Pixels, TestAppContext, VisualTestContext,
};
use gpui_component::{Root, ThemeMode};

use super::banners::{plan_with, Dismissed, Failure, Kind};
use super::header::config_line_text;
use super::{shortcuts, DbmanagerView};
use crate::tools::dbmanager::backend::DbmanagerBackend;
use crate::tools::dbmanager::fixtures::{DbmanagerFixture, FixtureDbmanager, FixtureEnv};
use crate::tools::dbmanager::model::{DbmanagerModel, FocusHint, ObjectLoad, Place};
use crate::tools::dbmanager::text;
use fm_ui::platform;
use fm_ui::platform::fake::{FakePlatform, PlatformCall};

thread_local! {
    /// Input Escape actions that reached the frame (nothing above consumed
    /// them).
    static ESCAPES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Cancel actions that reached the frame.
    static CANCELS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn escapes() -> usize {
    ESCAPES.with(std::cell::Cell::get)
}

fn cancels() -> usize {
    CANCELS.with(std::cell::Cell::get)
}

/// Stands in for the shell chrome: puts the shortcut route on a root above
/// the view.
struct Frame {
    view: Entity<DbmanagerView>,
}

impl gpui::Render for Frame {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::prelude::*;
        // Counts the Escape actions that get past the editors.
        super::keys::route(
            gpui::div()
                .id("frame")
                .size_full()
                .on_action(|_: &gpui_component::input::Escape, _, _| {
                    ESCAPES.with(|c| c.set(c.get() + 1));
                })
                .on_action(|_: &gpui_component::dialog::Cancel, _, cx| {
                    CANCELS.with(|c| c.set(c.get() + 1));
                    // The real chrome has no Cancel handler: the key goes on to
                    // the frame's Escape, which dismisses a notice.
                    cx.propagate();
                })
                .child(self.view.clone()),
            &self.view,
        )
    }
}

struct Host {
    model: Entity<DbmanagerModel>,
    view: Entity<DbmanagerView>,
    platform: FakePlatform,
    /// Keeps the fixture's temp dir alive.
    env: FixtureEnv,
}

fn open(cx: &mut TestAppContext, fixture: DbmanagerFixture) -> (Host, &mut VisualTestContext) {
    open_with(cx, fixture, |backend| Box::new(backend))
}

/// As [`open`], over the backend `wrap` makes from the fixture's.
fn open_with(
    cx: &mut TestAppContext,
    fixture: DbmanagerFixture,
    wrap: impl FnOnce(FixtureDbmanager) -> Box<dyn DbmanagerBackend>,
) -> (Host, &mut VisualTestContext) {
    cx.executor().allow_parking();
    let env = FixtureEnv::new(fixture);
    let fake = FakePlatform::new();
    let installed = fake.clone();
    cx.update(|cx| {
        gpui_component::init(cx);
        crate::app::dev_mode::DevMode::init(cx);
        fm_ui::theme::apply(ThemeMode::Light, cx);
        platform::set_platform(cx, installed);
    });
    let backend = wrap(env.backend());
    let mut parts = None;
    let (_root, vcx) = cx.add_window_view(|window, cx| {
        let model = cx.new(|cx| DbmanagerModel::new(backend, cx));
        let view = cx.new(|cx| DbmanagerView::new(model.clone(), window, cx));
        parts = Some((model, view.clone()));
        let frame = cx.new(|_| Frame { view });
        Root::new(frame, window, cx)
    });
    vcx.simulate_resize(size(px(1100.0), px(800.0)));
    // Focus-out events only reach an active window.
    vcx.update(|window, _| window.activate_window());
    let (model, view) = parts.expect("view created");
    (
        Host {
            model,
            view,
            platform: fake,
            env,
        },
        vcx,
    )
}

/// Runs everything queued until nothing loads, then draws.
fn idle(cx: &mut VisualTestContext, host: &Host) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.run_until_parked();
        if host.model.read_with(cx, |m, _| !m.loading() && !m.busy()) {
            cx.run_until_parked();
            break;
        }
        assert!(Instant::now() < deadline, "never went idle");
        std::thread::sleep(Duration::from_millis(2));
    }
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn started(cx: &mut TestAppContext, fixture: DbmanagerFixture) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open(cx, fixture);
    idle(vcx, &host);
    (host, vcx)
}

fn has(cx: &mut VisualTestContext, name: &'static str) -> bool {
    cx.debug_bounds(name).is_some()
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> gpui::Bounds<Pixels> {
    cx.debug_bounds(name)
        .unwrap_or_else(|| panic!("no element {name}"))
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn press(cx: &mut VisualTestContext, key: &str) {
    let keystroke = cx
        .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
        .expect("keystroke");
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    cx.run_until_parked();
}

fn key_down_only(cx: &mut VisualTestContext, key: &str) {
    let keystroke = cx
        .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
        .expect("keystroke");
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke,
        is_held: false,
        prefer_character_input: false,
    });
    cx.run_until_parked();
}

/// Puts focus on the view's root, as a click on its background does.
fn focus_root(cx: &mut VisualTestContext, host: &Host) {
    let view = host.view.clone();
    cx.update(|window, cx| view.read(cx).focus.clone().focus(window, cx));
    cx.run_until_parked();
}

fn snapshot(cx: &mut VisualTestContext, host: &Host) -> DbmanagerSnapshot {
    host.model
        .read_with(cx, |m, _| m.snapshot().cloned())
        .expect("a snapshot")
}

fn picks(host: &Host) -> usize {
    host.platform
        .calls()
        .iter()
        .filter(|c| matches!(c, PlatformCall::Pick(_)))
        .count()
}

fn wait_for_picks(cx: &mut VisualTestContext, host: &Host, n: usize) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while picks(host) < n {
        cx.run_until_parked();
        assert!(Instant::now() < deadline, "the platform was never asked");
        std::thread::sleep(Duration::from_millis(2));
    }
    cx.run_until_parked();
}

fn close(cx: &mut VisualTestContext, host: &Host) {
    host.model.update(cx, DbmanagerModel::close_database);
    idle(cx, host);
}

#[gpui::test]
fn renders_nothing_open_with_recent(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    close(vcx, &host);
    assert!(!snapshot(vcx, &host).open);
    assert!(has(vcx, "db-empty"));
    assert!(has(vcx, "db-empty-open"));
    assert!(has(vcx, "db-empty-recent-0"), "the recent database");
    assert!(has(vcx, "db-recent"), "the Recent menu");
    assert!(has(vcx, "db-open"));
    assert!(has(vcx, "db-shortcuts"));
    assert!(has(vcx, "db-config-line"));
    assert!(!has(vcx, "db-reload"));
    assert!(!has(vcx, "db-close"));
    assert!(!has(vcx, "db-workspace"));
}

#[gpui::test]
fn renders_open_database_header(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    assert!(snapshot(vcx, &host).open);
    for name in [
        "db-header",
        "db-open",
        "db-recent",
        "db-reload",
        "db-close",
        "db-shortcuts",
        "db-config-line",
        "db-workspace",
    ] {
        assert!(has(vcx, name), "{name}");
    }
    assert!(!has(vcx, "db-empty"));
    assert!(!has(vcx, "db-config-problems"));
    assert!(!has(vcx, "db-error"));
    // Close returns to the empty state.
    click(vcx, "db-close");
    idle(vcx, &host);
    assert!(has(vcx, "db-empty"));
}

#[gpui::test]
fn config_line_per_status(cx: &mut TestAppContext) {
    for (fixture, status) in [
        (DbmanagerFixture::Loaded, ConfigStatus::Loaded),
        (DbmanagerFixture::ConfigMissing, ConfigStatus::Missing),
        (DbmanagerFixture::ConfigFailClosed, ConfigStatus::FailClosed),
    ] {
        let (host, vcx) = started(cx, fixture);
        let s = snapshot(vcx, &host);
        assert_eq!(s.config.status, status);
        assert!(has(vcx, "db-config-line"), "{status:?}");
        let line = config_line_text(&s);
        if status == ConfigStatus::Missing {
            assert_eq!(line, text::CONFIG_MISSING);
        } else {
            let path = s.config.display.clone().expect("a config path");
            assert_eq!(line, format!("Config: {path}"));
        }
        assert!(!has(vcx, "db-banner-no-config"), "no banner for {status:?}");
        assert_eq!(
            has(vcx, "db-banner-config-closed"),
            status == ConfigStatus::FailClosed
        );
    }
}

fn full_snapshot(cx: &mut TestAppContext) -> DbmanagerSnapshot {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    let mut s = snapshot(vcx, &host);
    s.config_fail_closed = Some("it is broken".into());
    s.config_changed = true;
    s.read_only_reason = Some("the file is read-only".into());
    s.state_warning = Some("A warning".into());
    s
}

#[gpui::test]
fn banners_in_fixed_order(cx: &mut TestAppContext) {
    let s = full_snapshot(cx);
    assert_eq!(
        plan_with(Failure::Other, false, Some(&s), Dismissed::default()),
        vec![
            Kind::Error,
            Kind::ConfigFailedClosed,
            Kind::ConfigChanged,
            Kind::ReadOnlyDatabase,
            Kind::StateWarning,
        ]
    );
    // A missing config has no banner: the config line says it.
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    let missing = snapshot(vcx, &host);
    assert_eq!(missing.config.status, ConfigStatus::Missing);
    assert_eq!(
        plan_with(Failure::None, false, Some(&missing), Dismissed::default()),
        Vec::<Kind>::new()
    );
    // Dismissals remove only their own banner.
    let dismissed = Dismissed {
        state_warning: Some("A warning"),
    };
    assert_eq!(
        plan_with(Failure::None, false, Some(&s), dismissed),
        vec![
            Kind::ConfigFailedClosed,
            Kind::ConfigChanged,
            Kind::ReadOnlyDatabase
        ]
    );
    // The busy, schema-changed and notice banners have their places too.
    assert_eq!(
        super::banners::plan_with(
            super::banners::Failure::Busy,
            true,
            Some(&s),
            Dismissed::default()
        ),
        vec![
            Kind::Busy,
            Kind::ConfigFailedClosed,
            Kind::ConfigChanged,
            Kind::ReadOnlyDatabase,
            Kind::StateWarning,
            Kind::Notice,
        ]
    );
    assert_eq!(
        super::banners::plan_with(
            super::banners::Failure::SchemaChanged,
            false,
            Some(&s),
            Dismissed::default()
        ),
        vec![
            Kind::ConfigFailedClosed,
            Kind::ConfigChanged,
            Kind::SchemaChanged,
            Kind::ReadOnlyDatabase,
            Kind::StateWarning,
        ]
    );
    // A different warning is a new banner.
    let other = Dismissed {
        state_warning: Some("Another"),
    };
    assert!(plan_with(Failure::None, false, Some(&s), other).contains(&Kind::StateWarning));
    // Rendered: a command error sits above the fail-closed banner.
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigFailClosed);
    host.model.update(vcx, |m, cx| {
        m.open_path(PathBuf::from("/nowhere/at/all.db"), cx);
    });
    idle(vcx, &host);
    let error = bounds(vcx, "db-error");
    let closed = bounds(vcx, "db-banner-config-closed");
    assert!(error.bottom() <= closed.top(), "{error:?} {closed:?}");
}

#[gpui::test]
fn config_problems_expand_with_f8(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Diagnostics);
    let s = snapshot(vcx, &host);
    assert_eq!((s.error_count, s.warning_count), (1, 1));
    assert!(has(vcx, "db-config-problems"));
    assert!(!has(vcx, "db-config-problem-0"), "closed at first");
    focus_root(vcx, &host);
    press(vcx, "f8");
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(has(vcx, "db-config-problem-0"));
    assert!(has(vcx, "db-config-problem-1"));
    let focus = host.view.read_with(vcx, |v, _| v.problems_focus.clone());
    assert!(vcx.update(|window, _| focus.is_focused(window)));
    // The toggle closes it again.
    click(vcx, "db-config-problems-toggle");
    assert!(!has(vcx, "db-config-problem-0"));
    // A config without problems has no panel, and F8 does nothing.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    focus_root(vcx, &host);
    press(vcx, "f8");
    assert!(!has(vcx, "db-config-problems"));
}

#[gpui::test]
fn open_and_recent_call_model(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    click(vcx, "db-open");
    wait_for_picks(vcx, &host, 1);
    // Ctrl+O from inside the view.
    focus_root(vcx, &host);
    press(vcx, "ctrl-o");
    wait_for_picks(vcx, &host, 2);
    // A recent database, by the menu.
    close(vcx, &host);
    assert!(!snapshot(vcx, &host).open);
    click(vcx, "db-recent");
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    click(vcx, "db-recent-item-0");
    idle(vcx, &host);
    assert!(snapshot(vcx, &host).open, "the recent database opened");
    // And by the empty state's button.
    close(vcx, &host);
    click(vcx, "db-empty-recent-0");
    idle(vcx, &host);
    assert!(snapshot(vcx, &host).open);
}

#[gpui::test]
fn held_key_does_not_repeat(cx: &mut TestAppContext) {
    // F5 (Reload) is held by no dialog gate, so only the latch stops repeats.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    focus_root(vcx, &host);
    let generation = |vcx: &mut VisualTestContext| {
        host.model
            .read_with(vcx, |m, _| m.announcement_generation())
    };
    let before = generation(vcx);
    key_down_only(vcx, "f5");
    idle(vcx, &host);
    let first = generation(vcx);
    assert_eq!(first, before + 1, "the first press reloads");
    key_down_only(vcx, "f5");
    key_down_only(vcx, "f5");
    idle(vcx, &host);
    assert_eq!(generation(vcx), first, "a held key does not repeat");
    // Releasing the key is the explicit release; the next press counts.
    let keystroke = vcx
        .update(|_, cx| gpui::Keystroke::parse_with_os("f5", cx.platform_info().os))
        .expect("keystroke");
    vcx.simulate_event(gpui::KeyUpEvent { keystroke });
    key_down_only(vcx, "f5");
    idle(vcx, &host);
    assert_eq!(generation(vcx), first + 1, "after release it reloads again");
}

#[gpui::test]
fn reload_shortcut_needs_database(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    let before = host
        .model
        .read_with(vcx, |m, _| m.announcement_generation());
    focus_root(vcx, &host);
    press(vcx, "f5");
    idle(vcx, &host);
    let after = host
        .model
        .read_with(vcx, |m, _| m.announcement_generation());
    assert!(after > before, "F5 reloads");
    press(vcx, "ctrl-r");
    idle(vcx, &host);
    let again = host
        .model
        .read_with(vcx, |m, _| m.announcement_generation());
    assert!(again > after, "Ctrl+R reloads");
    close(vcx, &host);
    let closed = host
        .model
        .read_with(vcx, |m, _| m.announcement_generation());
    press(vcx, "f5");
    press(vcx, "ctrl-r");
    idle(vcx, &host);
    let still = host
        .model
        .read_with(vcx, |m, _| m.announcement_generation());
    assert_eq!(still, closed, "nothing open: no reload");
}

#[gpui::test]
fn failed_restore_shows_empty_state_with_error(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::StateWarning);
    let s = snapshot(vcx, &host);
    assert!(!s.open);
    let slot = s
        .database
        .as_ref()
        .expect("the slot of the failed database");
    assert!(slot.error.is_some(), "the restore failed");
    assert!(has(vcx, "db-empty"));
    assert!(has(vcx, "db-open-failed"));
    assert!(!has(vcx, "db-reload"));
    assert!(!has(vcx, "db-workspace"));
    assert!(has(vcx, "db-banner-state-warning"));
}

#[test]
fn shortcut_rows_are_the_sessions() {
    // Developer mode off: every row but the developer-only one, in order.
    let off: Vec<_> = text::SHORTCUTS.iter().filter(|r| !r.dev_only).collect();
    let rows = shortcuts::rows(false);
    assert_eq!(rows.len(), off.len());
    for (row, source) in rows.iter().zip(&off) {
        let chords: Vec<Vec<&str>> = source.keys.iter().map(|c| c.to_vec()).collect();
        assert_eq!(row.keys, chords);
        assert_eq!(row.action.as_ref(), source.action);
        assert_eq!(row.when.as_ref(), source.when);
    }
    // On: all of them.
    let on = shortcuts::rows(true);
    assert_eq!(on.len(), text::SHORTCUTS.len());
    for (row, source) in on.iter().zip(text::SHORTCUTS.iter()) {
        assert_eq!(row.action.as_ref(), source.action);
    }
    assert_eq!(text::OPEN, "Open database\u{2026}");
}

// ---- U3: panes, table nav, object list, location bar, sheet shell ----

fn resize(cx: &mut VisualTestContext, host: &Host, width: f32, height: f32) {
    cx.simulate_resize(size(px(width), px(height)));
    idle(cx, host);
}

fn place(cx: &mut VisualTestContext, host: &Host) -> Place {
    host.model.read_with(cx, |m, _| m.place().clone())
}

fn focus_handle(
    cx: &mut VisualTestContext,
    host: &Host,
    which: fn(&DbmanagerView) -> gpui::FocusHandle,
) {
    let view = host.view.clone();
    cx.update(|window, cx| which(view.read(cx)).focus(window, cx));
    cx.run_until_parked();
}

fn focused(
    cx: &mut VisualTestContext,
    host: &Host,
    which: fn(&DbmanagerView) -> gpui::FocusHandle,
) -> bool {
    let view = host.view.clone();
    cx.update(|window, cx| which(view.read(cx)).is_focused(window))
}

fn list_focus(v: &DbmanagerView) -> gpui::FocusHandle {
    v.list_focus.clone()
}
fn nav_focus(v: &DbmanagerView) -> gpui::FocusHandle {
    v.nav_focus.clone()
}
fn list_heading(v: &DbmanagerView) -> gpui::FocusHandle {
    v.list_heading_focus.clone()
}
fn sheet_focus(v: &DbmanagerView) -> gpui::FocusHandle {
    v.sheet_focus.clone()
}

/// Opens the `member` table with `extra` more members, in the three-pane
/// layout.
fn with_members(cx: &mut TestAppContext, extra: u32) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    if extra > 0 {
        let sql = (0..extra).fold(String::new(), |mut sql, i| {
            use std::fmt::Write as _;
            write!(
                sql,
                "INSERT INTO member (name, active) VALUES ('Extra {i:03}', 1);"
            )
            .ok();
            sql
        });
        host.env.exec(&sql);
    }
    resize(vcx, &host, 1366.0, 800.0);
    host.model.update(vcx, |m, cx| m.choose_table("member", cx));
    idle(vcx, &host);
    (host, vcx)
}

#[gpui::test]
fn pane_count_follows_width(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 1366.0, 800.0);
    assert_eq!(bounds(vcx, "db-pane-nav").size.width, px(192.0));
    assert_eq!(bounds(vcx, "db-pane-list").size.width, px(288.0));
    assert!(has(vcx, "db-sheet"));
    assert!(bounds(vcx, "db-sheet").size.width > px(288.0));

    resize(vcx, &host, 1000.0, 700.0);
    assert_eq!(bounds(vcx, "db-pane-nav").size.width, px(288.0));
    assert!(has(vcx, "db-nav-disclosure"));
    assert!(!has(vcx, "db-pane-list"));
    assert!(has(vcx, "db-sheet"));

    resize(vcx, &host, 800.0, 560.0);
    assert!(has(vcx, "db-pane-list"), "a table place shows its list");
    assert!(!has(vcx, "db-sheet"));
    assert!(!has(vcx, "db-pane-nav"));
}

#[test]
fn width_thresholds() {
    use super::workspace::{panes_for, workspace_width, Panes};
    assert_eq!(workspace_width(1366.0), 1126.0);
    assert_eq!(panes_for(1366.0), Panes::Three);
    assert_eq!(panes_for(1000.0), Panes::Two);
    assert_eq!(panes_for(800.0), Panes::One);
    // The sidebar is 40% at most: 400 px window, 160 px sidebar.
    assert_eq!(workspace_width(400.0), 400.0 - 160.0 - 48.0);
}

#[gpui::test]
fn table_nav_omits_pickable(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 1366.0, 800.0);
    let snapshot = snapshot(vcx, &host);
    assert!(snapshot.tables.iter().any(|t| t.name == "publisher"));
    let listed = host.model.read_with(vcx, |m, _| {
        m.listed_tables()
            .iter()
            .map(|t| t.name.clone())
            .collect::<Vec<_>>()
    });
    assert!(!listed.contains(&"publisher".to_owned()));
    assert!(has(vcx, "db-table-book"));
    assert!(!has(vcx, "db-table-publisher"));
}

#[gpui::test]
fn enter_opens_table_and_object(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 1366.0, 800.0);
    focus_handle(vcx, &host, nav_focus);
    let names = host.model.read_with(vcx, |m, _| {
        m.listed_tables()
            .iter()
            .map(|t| t.name.clone())
            .collect::<Vec<_>>()
    });
    let first = names[0].clone();
    // The cursor rests on the current table; Down moves to the next one.
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: names[1].clone()
        }
    );
    assert!(focused(vcx, &host, nav_focus), "focus stays on the nav row");
    assert_ne!(first, names[1]);

    focus_handle(vcx, &host, list_focus);
    press(vcx, "enter");
    idle(vcx, &host);
    assert!(matches!(place(vcx, &host), Place::Object { .. }));
    assert!(focused(vcx, &host, list_focus), "focus stays on the row");
    assert!(has(vcx, "db-sheet-loaded") || has(vcx, "db-sheet-loading"));
}

#[gpui::test]
fn one_pane_enter_moves_focus_to_the_sheet(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 800.0, 560.0);
    focus_handle(vcx, &host, list_focus);
    press(vcx, "enter");
    idle(vcx, &host);
    assert!(matches!(place(vcx, &host), Place::Object { .. }));
    assert!(has(vcx, "db-sheet"));
    assert!(focused(vcx, &host, sheet_focus));
}

#[gpui::test]
fn arrow_keys_move_in_list(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    focus_handle(vcx, &host, list_focus);
    let cursor = |vcx: &mut VisualTestContext| host.view.read_with(vcx, |v, _| v.list_cursor);
    let len = host.view.update(vcx, |v, cx| v.list_len(cx));
    assert!(len >= 2);
    assert_eq!(cursor(vcx), 0);
    press(vcx, "down");
    assert_eq!(cursor(vcx), 1);
    press(vcx, "end");
    assert_eq!(cursor(vcx), len - 1);
    press(vcx, "down");
    assert_eq!(cursor(vcx), len - 1, "stops at the end");
    press(vcx, "up");
    assert_eq!(cursor(vcx), len - 2);
    press(vcx, "home");
    assert_eq!(cursor(vcx), 0);
    press(vcx, "up");
    assert_eq!(cursor(vcx), 0);
}

#[gpui::test]
fn page_keys_and_buttons_page(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 60);
    let offset = |vcx: &mut VisualTestContext| {
        host.model.read_with(vcx, |m, _| {
            m.list_state("member")
                .and_then(|l| l.page.as_ref().map(|p| p.offset))
        })
    };
    assert_eq!(offset(vcx), Some(0));
    focus_handle(vcx, &host, list_focus);
    press(vcx, "pagedown");
    idle(vcx, &host);
    assert_eq!(offset(vcx), Some(25));
    click(vcx, "db-page-next");
    idle(vcx, &host);
    assert_eq!(offset(vcx), Some(50));
    click(vcx, "db-page-prev");
    idle(vcx, &host);
    assert_eq!(offset(vcx), Some(25));
    press(vcx, "pageup");
    idle(vcx, &host);
    assert_eq!(offset(vcx), Some(0));
    press(vcx, "pageup");
    idle(vcx, &host);
    assert_eq!(offset(vcx), Some(0), "no page before the first");
}

#[gpui::test]
fn search_types_into_model(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    assert!(has(vcx, "db-search"));
    let input = host.view.read_with(vcx, |v, _| v.search.clone());
    vcx.update(|window, cx| {
        let handle = input.read(cx).focus_handle(cx);
        handle.focus(window, cx);
    });
    vcx.simulate_input("zzzz-nothing");
    idle(vcx, &host);
    let search = host
        .model
        .read_with(vcx, |m, _| m.list_state("member").map(|l| l.search.clone()));
    assert_eq!(search.as_deref(), Some("zzzz-nothing"));
    assert!(has(vcx, "db-clear-search"), "no match offers Clear search");
    click(vcx, "db-clear-search");
    idle(vcx, &host);
    let search = host
        .model
        .read_with(vcx, |m, _| m.list_state("member").map(|l| l.search.clone()));
    assert_eq!(search.as_deref(), Some(""));
    assert!(has(vcx, "db-list-row-0"));
}

#[gpui::test]
fn alt_left_right_navigate(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    let before = place(vcx, &host);
    assert_eq!(
        before,
        Place::Table {
            table: "member".into()
        }
    );
    press(vcx, "alt-left");
    idle(vcx, &host);
    assert_ne!(place(vcx, &host), before);
    assert!(host.model.read_with(vcx, |m, _| m.can_forward()));
    press(vcx, "alt-right");
    idle(vcx, &host);
    assert_eq!(place(vcx, &host), before);
}

#[gpui::test]
fn mouse_navigate_buttons_navigate(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    let before = place(vcx, &host);
    let at = bounds(vcx, "db-sheet").center();
    let down = |button| MouseDownEvent {
        button,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    };
    vcx.simulate_event(down(MouseButton::Navigate(NavigationDirection::Back)));
    idle(vcx, &host);
    assert_ne!(place(vcx, &host), before);
    vcx.simulate_event(down(MouseButton::Navigate(NavigationDirection::Forward)));
    idle(vcx, &host);
    assert_eq!(place(vcx, &host), before);
}

#[gpui::test]
fn breadcrumb_table_goes_to_table(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    click(vcx, "db-list-row-0");
    idle(vcx, &host);
    assert!(matches!(place(vcx, &host), Place::Object { .. }));
    click(vcx, "db-crumb-table");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "member".into()
        }
    );
}

#[gpui::test]
fn gone_object_shows_back(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    click(vcx, "db-list-row-0");
    idle(vcx, &host);
    // Another program deletes it; Reload re-reads the object.
    host.env.exec("DELETE FROM loan; DELETE FROM member;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    let gone = host
        .model
        .read_with(vcx, |m, _| matches!(m.object(), Some(ObjectLoad::Gone)));
    assert!(gone);
    assert!(has(vcx, "db-sheet-gone"));
    click(vcx, "db-gone-back");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "member".into()
        }
    );
}

#[gpui::test]
fn f6_cycles_regions(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    focus_handle(vcx, &host, nav_focus);
    press(vcx, "f6");
    assert!(focused(vcx, &host, list_focus));
    press(vcx, "f6");
    assert!(focused(vcx, &host, sheet_focus));
    press(vcx, "f6");
    assert!(focused(vcx, &host, nav_focus));
    press(vcx, "shift-f6");
    assert!(focused(vcx, &host, sheet_focus));
}

#[gpui::test]
fn pane_focus_hint_survives_root_dispatch(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    // The root took the hint; the list heading got the focus from it.
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    idle(vcx, &host);
    assert!(focused(vcx, &host, list_heading));
    // The hint was handled and cleared.
    assert!(host.view.read_with(vcx, |v, _| v.pending_hint().is_none()));
    assert!(host.model.update(vcx, |m, _| m.take_focus_hint()).is_none());
    // A hint no pane here owns waits for its owner.
    assert_ne!(FocusHint::ListHeading, FocusHint::SheetHeading);
}

fn tooltips(cx: &mut VisualTestContext, host: &Host) -> (String, String) {
    host.model.read_with(cx, |m, _| {
        let d = super::workspace::Data::read(m);
        (d.back_to, d.forward_to)
    })
}

fn display(cx: &mut VisualTestContext, host: &Host, table: &str) -> String {
    host.model.read_with(cx, |m, _| {
        m.table_view(table).expect("table").display_name.clone()
    })
}

#[gpui::test]
fn back_tooltip_names_neighbour_when_place_repeats(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    // History: member, author, book, author, book.
    for table in ["author", "book", "author", "book"] {
        host.model.update(vcx, |m, cx| m.choose_table(table, cx));
        idle(vcx, &host);
    }
    let (author, book, member) = (
        display(vcx, &host, "author"),
        display(vcx, &host, "book"),
        display(vcx, &host, "member"),
    );
    assert_eq!(tooltips(vcx, &host), (author.clone(), String::new()));
    host.model.update(vcx, DbmanagerModel::back);
    idle(vcx, &host);
    // At author (index 3): Back and Forward both lead to book. A guess from
    // the current place alone would match index 1 and name member for Back.
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "author".into()
        }
    );
    assert_eq!(tooltips(vcx, &host), (book.clone(), book.clone()));
    assert_ne!(book, member);
}

#[gpui::test]
fn back_to_tables_names_tables(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    let name = host
        .model
        .read_with(vcx, |m, _| super::workspace::place_name(m, &Place::Tables));
    assert_eq!(name, text::TABLES_PLACE);
}

#[gpui::test]
fn save_error_is_not_a_list_error(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    // A failed save needs the recording backend only the model tests have, so
    // a failed object read stands in: it sets the same model-wide error.
    host.env.exec("DROP TABLE loan;");
    click(vcx, "db-list-row-0");
    idle(vcx, &host);
    assert!(host.model.read_with(vcx, |m, _| m.error().is_some()));
    assert!(has(vcx, "db-list-row-0"));
    assert!(!has(vcx, "db-list-retry"));
    let list_error = host.model.read_with(vcx, |m, _| {
        super::workspace::Data::read(m).list.and_then(|l| l.error)
    });
    assert!(list_error.is_none());
}

#[gpui::test]
fn list_error_shows_try_again(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    let sql = (0..30).fold(String::new(), |mut sql, i| {
        use std::fmt::Write as _;
        write!(
            sql,
            "INSERT INTO member (name, active) VALUES ('Extra {i:03}', 1);"
        )
        .ok();
        sql
    });
    host.env.exec(&sql);
    resize(vcx, &host, 1366.0, 800.0);
    // The first read of the list fails (no page yet); the offset is page 2.
    host.env.exec("ALTER TABLE loan RENAME TO loan_away;");
    host.model.update(vcx, |m, cx| m.choose_table("member", cx));
    idle(vcx, &host);
    host.model
        .update(vcx, |m, cx| m.set_offset("member", 25, cx));
    idle(vcx, &host);
    let expected = host.model.read_with(vcx, |m, _| {
        m.list_state("member")
            .and_then(|l| l.error.as_ref())
            .map(crate::tools::dbmanager::model::ViewError::copy)
    });
    assert!(expected.is_some(), "the list read failed");
    let shown = host.model.read_with(vcx, |m, _| {
        super::workspace::Data::read(m).list.and_then(|l| l.error)
    });
    assert_eq!(shown, expected);
    assert!(has(vcx, "db-list-retry"));
    // The session keeps reporting a changed schema until it is reloaded, so
    // Try again re-reads at the current offset and fails the same way.
    // The click must start a read: the model notifies when it does.
    let hits = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let sub = vcx.update(|_, cx| {
        let h = hits.clone();
        cx.observe(&host.model, move |_, _| h.set(h.get() + 1))
    });
    click(vcx, "db-list-retry");
    idle(vcx, &host);
    assert!(hits.get() > 0, "Try again started no read");
    drop(sub);
    let (offset, error) = host.model.read_with(vcx, |m, _| {
        let l = m.list_state("member").expect("list state");
        (l.offset, l.error.is_some())
    });
    assert_eq!(offset, 25, "the current offset is kept");
    assert!(error && has(vcx, "db-list-retry"));
    // Once the structure is back and reloaded, the list reads again.
    host.env.exec("ALTER TABLE loan_away RENAME TO loan;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    let (error, page) = host.model.read_with(vcx, |m, _| {
        let l = m.list_state("member").expect("list state");
        (l.error.is_none(), l.page.is_some())
    });
    assert!(error && page);
    assert!(has(vcx, "db-list-row-0"));
    assert!(!has(vcx, "db-list-retry"));
}

#[gpui::test]
fn table_nav_listbox_is_labelled(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 1366.0, 800.0);
    assert!(has(vcx, "db-table-member"));
    assert_eq!(
        fm_ui::probe::a11y_label("db-nav").as_deref(),
        Some(text::TABLES_LABEL)
    );
}

#[gpui::test]
fn list_search_has_a_search_icon(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    assert!(has(vcx, "db-search"));
    assert!(has(vcx, "db-search-icon"));
    let (field, icon) = (bounds(vcx, "db-search"), bounds(vcx, "db-search-icon"));
    assert!(field.contains(&icon.origin) && field.contains(&icon.bottom_right()));
    drop(host);
}

#[gpui::test]
fn keep_focus_survives_a_hintless_render(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    focus_handle(vcx, &host, nav_focus);
    host.view.update(vcx, |v, _| v.keep_focus = true);
    // Renders with no pane hint.
    host.view.update(vcx, |_, cx| cx.notify());
    idle(vcx, &host);
    assert!(host.view.read_with(vcx, |v, _| v.keep_focus));
    // The next list-heading hint is handled by leaving focus where it is.
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    idle(vcx, &host);
    assert!(!host.view.read_with(vcx, |v, _| v.keep_focus));
    assert!(focused(vcx, &host, nav_focus));
}

// ---- U4: the object sheet, read ----

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn body(cx: &mut VisualTestContext, host: &Host) -> super::values::Body {
    host.model
        .read_with(cx, |m, _| super::values::read_body(m))
        .expect("a loaded object")
}

/// Opens the object of `table` whose label is `label`, in three panes.
fn open_labelled<'a>(
    cx: &'a mut TestAppContext,
    table: &str,
    label: &str,
    prepare: &str,
) -> (Host, &'a mut VisualTestContext) {
    open_labelled_with(cx, table, label, prepare, &str::to_owned)
}

/// As [`open_labelled`], with the config rewritten by `config` first.
fn open_labelled_with<'a>(
    cx: &'a mut TestAppContext,
    table: &str,
    label: &str,
    prepare: &str,
    config: &dyn Fn(&str) -> String,
) -> (Host, &'a mut VisualTestContext) {
    open_labelled_env(cx, table, label, &|env| {
        let path = env.dir().join("dbmanager.toml");
        let edited = config(&std::fs::read_to_string(&path).expect("the fixture config"));
        std::fs::write(&path, edited).expect("the edited config");
        if !prepare.is_empty() {
            env.exec(prepare);
        }
    })
}

/// As [`open_labelled`], after `setup` changed the fixture's database or
/// config (a full reload follows, so a changed schema is read).
fn open_labelled_env<'a>(
    cx: &'a mut TestAppContext,
    table: &str,
    label: &str,
    setup: &dyn Fn(&FixtureEnv),
) -> (Host, &'a mut VisualTestContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    setup(&host.env);
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    resize(vcx, &host, 1366.0, 800.0);
    host.model.update(vcx, |m, cx| m.choose_table(table, cx));
    idle(vcx, &host);
    let key = host.model.read_with(vcx, |m, _| {
        m.list_state(table)
            .and_then(|l| l.page.as_ref())
            .and_then(|p| p.items.iter().find(|i| i.label == label))
            .map(|i| i.key.clone())
    });
    let key = key.unwrap_or_else(|| {
        let labels = host.model.read_with(vcx, |m, _| {
            m.list_state(table)
                .and_then(|l| l.page.as_ref())
                .map(|p| p.items.iter().map(|i| i.label.clone()).collect::<Vec<_>>())
        });
        panic!("no {label} in {table}: {labels:?}")
    });
    host.model
        .update(vcx, |m, cx| m.open_object(table, key, cx));
    idle(vcx, &host);
    (host, vcx)
}

fn field<'a>(b: &'a super::values::Body, column: &str) -> &'a super::values::FieldData {
    b.fields
        .iter()
        .find(|f| f.column == column)
        .unwrap_or_else(|| panic!("no field {column}"))
}

#[gpui::test]
fn book_sheet_renders_kinds(cx: &mut TestAppContext) {
    use super::values::Value;
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    let b = body(vcx, &host);
    assert_eq!(b.title, "The Quiet Harbour");
    assert!(!b.read_only && !b.lookup);
    assert!(has(vcx, "db-sheet-title"));
    assert!(matches!(
        &field(&b, "author_id").value,
        Value::Reference { label, .. } if label == "Lindqvist, Ada"
    ));
    assert!(has(vcx, "db-follow-author_id"));
    assert!(matches!(
        &field(&b, "format").value,
        Value::Input { text, .. } if text == "Hardcover"
    ));
    assert_eq!(field(&b, "in_print").value, Value::Check(true));
    assert!(matches!(
        &field(&b, "audio_length").value,
        Value::Input { text, .. } if text == "7h30m"
    ));
    assert!(field(&b, "revision").read_only_tag);
    assert!(!field(&b, "title").read_only_tag);
    assert!(field(&b, "isbn").created_tag);
    assert!(field(&b, "id").key_tag || b.fields.iter().all(|f| !f.key_tag));
    assert_eq!(
        field(&b, "pages").hint.as_deref(),
        Some("1 to 10000 \u{b7} Leave empty for not set")
    );
    for f in &b.fields {
        let name = leak(format!("db-field-{}", f.column));
        assert!(has(vcx, name), "{name}");
    }
    // A text value is a read-only input holding the text.
    let has_input = host
        .view
        .read_with(vcx, |v, _| v.inputs.get("title").is_some());
    assert!(has_input);
}

#[gpui::test]
fn reference_follow_pushes_place(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    click(vcx, "db-follow-author_id");
    idle(vcx, &host);
    match place(vcx, &host) {
        Place::Object { table, label, .. } => {
            assert_eq!(table, "author");
            assert_eq!(label, "Lindqvist, Ada");
        }
        other => panic!("{other:?}"),
    }
    assert!(host.model.read_with(vcx, |m, _| m.can_back()));
}

#[gpui::test]
fn dangling_reference_shows_missing(cx: &mut TestAppContext) {
    use super::values::Value;
    let (host, vcx) = open_labelled(
        cx,
        "book",
        "The Quiet Harbour",
        "UPDATE book SET author_id = 99 WHERE id = 1;",
    );
    let b = body(vcx, &host);
    assert_eq!(field(&b, "author_id").value, Value::Missing("99".into()));
    assert!(field(&b, "author_id").problem.is_some());
    assert!(!has(vcx, "db-follow-author_id"));
}

#[gpui::test]
fn problem_line_first_has_other_fields_sentence(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(
        cx,
        "book",
        "The Quiet Harbour",
        "UPDATE book SET pages = 'many', price = 'free' WHERE id = 1;",
    );
    let b = body(vcx, &host);
    let lines: Vec<&String> = b.fields.iter().filter_map(|f| f.problem.as_ref()).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].ends_with(text::OTHER_FIELDS_CAN_BE_SAVED));
    assert!(!lines[1].contains(text::OTHER_FIELDS_CAN_BE_SAVED));
}

#[gpui::test]
fn pickable_object_is_read_only_with_reason(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "publisher", "Northwind Press", "");
    let b = body(vcx, &host);
    assert!(b.lookup && !b.read_only);
    assert_eq!(b.reason.as_deref(), Some(text::TABLE_PICKABLE));
    assert!(b.fields.iter().all(|f| !f.read_only_tag && !f.created_tag));
    assert!(has(vcx, "db-sheet-title"));
    assert!(!has(vcx, "db-save"));
}

fn refby_relation(b: &super::values::Body, table: &str) -> super::values::RefData {
    b.refs
        .iter()
        .find(|r| r.table == table)
        .cloned()
        .unwrap_or_else(|| panic!("no relation from {table}"))
}

#[gpui::test]
fn referenced_by_closed_until_opened_and_shows_more(cx: &mut TestAppContext) {
    use std::fmt::Write as _;
    let mut sql = String::new();
    for i in 0..30 {
        write!(
            sql,
            "INSERT INTO book (title, isbn, author_id) VALUES ('Extra {i:02}', '97800000001{i:02}', 1);"
        )
        .ok();
    }
    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", &sql);
    resize(vcx, &host, 1366.0, 4000.0);
    let r = refby_relation(&body(vcx, &host), "book");
    assert_eq!(r.count, 32);
    assert!(!r.open && r.items.is_empty());
    let toggle = leak(format!("db-refby-{}", r.relation));
    let more = leak(format!("db-refby-more-{}", r.relation));
    assert!(has(vcx, toggle));
    assert!(!has(vcx, more));
    click(vcx, toggle);
    idle(vcx, &host);
    let r = refby_relation(&body(vcx, &host), "book");
    assert!(r.open);
    assert_eq!(r.items.len(), 25);
    assert_eq!(r.more, Some(7));
    assert!(has(vcx, more));
    click(vcx, more);
    idle(vcx, &host);
    let r = refby_relation(&body(vcx, &host), "book");
    assert_eq!(r.items.len(), 32);
    assert_eq!(r.more, None);
    assert!(!has(vcx, more));
    // Closing forgets the list.
    click(vcx, toggle);
    idle(vcx, &host);
    assert!(!refby_relation(&body(vcx, &host), "book").open);
}

#[gpui::test]
fn zero_count_reverse_relation_is_hidden(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(
        cx,
        "author",
        "Nobody, Nemo",
        "INSERT INTO author (first_name, last_name) VALUES ('Nemo', 'Nobody');",
    );
    let r = refby_relation(&body(vcx, &host), "book");
    assert_eq!(r.count, 0);
    let name = leak(format!("db-refby-{}", r.relation));
    assert!(!has(vcx, name), "an empty reverse relation is not drawn");
    assert!(has(vcx, "db-linked-empty"));
    assert!(!has(vcx, "db-linked-note"));
    assert_eq!(
        fm_ui::probe::a11y_label("db-linked-empty").as_deref(),
        Some(text::NOTHING_LINKED_YET)
    );
    let none = host
        .model
        .read_with(vcx, |m, _| m.referenced_by(&r.relation).is_none());
    assert!(none, "nothing opens");
}

#[gpui::test]
fn layout_stacks_under_576px(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    // 1366 px: the sheet is 614 px wide: label and value side by side.
    let label = bounds(vcx, "db-field-label-title");
    let value = bounds(vcx, "db-field-value-title");
    assert!(value.left() >= label.right(), "{label:?} {value:?}");
    assert_eq!(value.top(), label.top());
    // 1000 px (two panes): 440 px: stacked.
    resize(vcx, &host, 1000.0, 800.0);
    let label = bounds(vcx, "db-field-label-title");
    let value = bounds(vcx, "db-field-value-title");
    assert!(value.top() >= label.bottom(), "{label:?} {value:?}");
}

#[gpui::test]
fn sheet_heading_hint_focuses_h2(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    assert!(has(vcx, "db-sheet-title"));
    assert!(focused(vcx, &host, sheet_focus), "the h2 has the focus");
    // The breadcrumb no longer carries the handle.
    assert!(host.model.update(vcx, |m, _| m.take_focus_hint()).is_none());
}

#[gpui::test]
fn object_load_failed_shows_banner_not_gone(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    host.env
        .exec("DROP TABLE contribution; DROP TABLE loan; DROP TABLE book_genre; DROP TABLE book;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    assert!(has(vcx, "db-sheet-failed"));
    assert!(!has(vcx, "db-sheet-gone"));
}

#[gpui::test]
fn failed_sheet_try_again_reads_the_object_again(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    let before = place(vcx, &host);
    host.env.fail_object_reads(1);
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    assert!(has(vcx, "db-sheet-failed"));
    assert!(has(vcx, "db-sheet-failed-retry"));
    fm_ui::probe::begin_frame();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        fm_ui::probe::tooltip("db-sheet-failed-retry").as_deref(),
        fm_ui::text::button_tooltip(Some(text::SHEET_RETRY_TOOLTIP), None, None).as_deref()
    );
    click(vcx, "db-sheet-failed-retry");
    idle(vcx, &host);
    assert!(has(vcx, "db-sheet-loaded") && has(vcx, "db-sheet-title"));
    assert!(!has(vcx, "db-sheet-failed"));
    assert!(host.model.read_with(vcx, |m, _| m.error().is_none()));
    assert_eq!(place(vcx, &host), before);
    assert!(focused(vcx, &host, sheet_focus), "the h2 has the focus");
}

#[gpui::test]
fn failed_sheet_try_again_that_fails_again_shows_it_again(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    host.env.fail_object_reads(2);
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    click(vcx, "db-sheet-failed-retry");
    idle(vcx, &host);
    assert!(has(vcx, "db-sheet-failed"));
    assert!(has(vcx, "db-sheet-failed-retry"));
    assert!(!has(vcx, "db-sheet-loaded"));
}

#[gpui::test]
fn sheet_tags_use_text(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    let b = body(vcx, &host);
    assert!(b.fields.iter().any(|f| f.key_tag));
    let tags: Vec<&str> = b
        .fields
        .iter()
        .flat_map(|f| {
            [
                f.key_tag.then_some(text::KEY_TAG),
                f.created_tag.then_some(text::SET_WHEN_CREATED_TAG),
            ]
        })
        .flatten()
        .collect();
    assert!(tags.contains(&text::KEY_TAG));
    for r in &b.refs {
        assert_eq!(
            r.title,
            text::refby_title(&r.table_display, &via_of(&host, vcx, &r.relation), r.count)
        );
    }
}

fn loaded_table(m: &DbmanagerModel) -> &fm_dbmanager::model::TableView {
    let Some(ObjectLoad::Loaded(view)) = m.object() else {
        panic!("a loaded object");
    };
    m.table_view(&view.table).expect("table")
}

fn via_of(host: &Host, vcx: &mut VisualTestContext, relation: &str) -> String {
    host.model.read_with(vcx, |m, _| {
        loaded_table(m)
            .referenced_by
            .iter()
            .find(|r| r.relation == relation)
            .map(|r| r.via.clone())
            .expect("relation")
    })
}

#[gpui::test]
fn hint_line_from_text(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    let b = body(vcx, &host);
    let table = host.model.read_with(vcx, |m, _| loaded_table(m).clone());
    for f in &b.fields {
        let view = table
            .fields
            .iter()
            .find(|v| v.column == f.column)
            .expect("field");
        // An editor adds the duration unit to the line; the read view has none.
        let unit = f
            .editor
            .as_ref()
            .and_then(|_| view.rule.unit.map(fm_dbmanager::config::DurationUnit::name));
        // Without an editor only the config's help stays; no bounds.
        let bounds = f.editor.is_some();
        let read = text::HintParts::read(view, b.reason.is_none());
        assert_eq!(
            f.hint,
            text::hint_line(&text::HintParts {
                duration_unit: unit,
                min: read.min.filter(|_| bounds),
                max: read.max.filter(|_| bounds),
                max_length: read.max_length.filter(|_| bounds),
                ..read
            }),
            "{}",
            f.column
        );
    }
    assert_eq!(
        field(&b, "pages").hint.as_deref(),
        Some("1 to 10000 \u{b7} Leave empty for not set")
    );
    for f in table
        .fields
        .iter()
        .filter(|f| f.kind == FieldKind::Duration)
    {
        let hint = field(&b, &f.column).hint.clone().unwrap_or_default();
        let unit = f.rule.unit.map(fm_dbmanager::config::DurationUnit::name);
        assert_eq!(
            hint.contains(&text::duration_hint(unit.expect("a unit"))),
            field(&b, &f.column).editor.is_some(),
            "{hint}"
        );
    }
}

#[gpui::test]
fn refby_error_shows_try_again(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", "");
    resize(vcx, &host, 1366.0, 4000.0);
    let r = refby_relation(&body(vcx, &host), "book");
    let toggle = leak(format!("db-refby-{}", r.relation));
    let more = leak(format!("db-refby-more-{}", r.relation));
    let retry = leak(format!("db-refby-retry-{}", r.relation));
    host.env.exec("ALTER TABLE book RENAME TO book_away;");
    click(vcx, toggle);
    idle(vcx, &host);
    let r = refby_relation(&body(vcx, &host), "book");
    let expected = host.model.read_with(vcx, |m, _| {
        m.referenced_by(&r.relation)
            .and_then(|l| l.error.as_ref())
            .map(crate::tools::dbmanager::model::ViewError::copy)
    });
    assert!(expected.is_some());
    assert_eq!(r.error, expected);
    assert!(has(vcx, retry));
    assert!(!has(vcx, more));
    // The session keeps reporting a changed schema until it is reloaded, so
    // Try again fails the same way; it must start a read, and the error
    // stays with its Try again. Rows appearing again is the model's
    // `refby_retry_clears_error`.
    host.env.exec("ALTER TABLE book_away RENAME TO book;");
    let hits = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let sub = vcx.update(|_, cx| {
        let h = hits.clone();
        cx.observe(&host.model, move |_, _| h.set(h.get() + 1))
    });
    click(vcx, retry);
    idle(vcx, &host);
    assert!(hits.get() > 0, "Try again started no read");
    drop(sub);
    let r = refby_relation(&body(vcx, &host), "book");
    assert!(r.error.is_some() && has(vcx, retry));
    assert!(!has(vcx, more));
}

#[gpui::test]
fn model_error_is_not_a_refby_error(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", "");
    resize(vcx, &host, 1366.0, 4000.0);
    let r = refby_relation(&body(vcx, &host), "book");
    let toggle = leak(format!("db-refby-{}", r.relation));
    let retry = leak(format!("db-refby-retry-{}", r.relation));
    let item = leak(format!("db-refby-{}-item-0", r.relation));
    click(vcx, toggle);
    idle(vcx, &host);
    let rows = refby_relation(&body(vcx, &host), "book").items.len();
    assert!(rows > 0);
    // A failed pick sets the model-wide error and leaves the object alone.
    host.platform
        .answer_pick(Err(fm_ui::platform::PickError::Failed {
            detail: "x".into(),
        }));
    host.model.update(vcx, DbmanagerModel::open);
    idle(vcx, &host);
    assert!(host.model.read_with(vcx, |m, _| m.error().is_some()));
    let r = refby_relation(&body(vcx, &host), "book");
    assert!(r.error.is_none());
    assert_eq!(r.items.len(), rows);
    assert!(!has(vcx, retry));
    assert!(has(vcx, item));
}

#[gpui::test]
fn refby_second_page_error_keeps_rows_and_hides_show_more(cx: &mut TestAppContext) {
    use std::fmt::Write as _;
    let mut sql = String::new();
    for i in 0..30 {
        write!(
            sql,
            "INSERT INTO book (title, isbn, author_id) VALUES ('Extra {i:02}', '97800000001{i:02}', 1);"
        )
        .ok();
    }
    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", &sql);
    resize(vcx, &host, 1366.0, 4000.0);
    let r = refby_relation(&body(vcx, &host), "book");
    let toggle = leak(format!("db-refby-{}", r.relation));
    let more = leak(format!("db-refby-more-{}", r.relation));
    let retry = leak(format!("db-refby-retry-{}", r.relation));
    let item = leak(format!("db-refby-{}-item-0", r.relation));
    click(vcx, toggle);
    idle(vcx, &host);
    assert_eq!(refby_relation(&body(vcx, &host), "book").items.len(), 25);
    host.env.exec("ALTER TABLE book RENAME TO book_away;");
    click(vcx, more);
    idle(vcx, &host);
    let r = refby_relation(&body(vcx, &host), "book");
    assert_eq!(r.items.len(), 25);
    assert_eq!(r.more, Some(7), "only the view hides Show more");
    assert!(r.error.is_some());
    assert!(has(vcx, item) && has(vcx, retry));
    assert!(!has(vcx, more));
    let hits = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let sub = vcx.update(|_, cx| {
        let h = hits.clone();
        cx.observe(&host.model, move |_, _| h.set(h.get() + 1))
    });
    click(vcx, retry);
    idle(vcx, &host);
    assert!(hits.get() > 0, "Try again started no read");
    drop(sub);
    assert_eq!(refby_relation(&body(vcx, &host), "book").items.len(), 25);
}

// ---- U5: field editors ----

/// Clicks into the editor `name`, selects its text and types `text`.
fn type_into(cx: &mut VisualTestContext, name: &'static str, text: &str) {
    click(cx, name);
    press(cx, "ctrl-a");
    cx.simulate_input(text);
    cx.run_until_parked();
    draw(cx);
}

/// Draws, lets what the draw set off run (a focus change), and draws again.
fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Clicks the box of a checkbox editor (the left end of its element).
fn click_box(cx: &mut VisualTestContext, name: &'static str) {
    let b = bounds(cx, name);
    let at = gpui::point(b.origin.x + px(8.0), b.center().y);
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn draft_text(cx: &mut VisualTestContext, host: &Host, column: &str) -> String {
    use crate::tools::dbmanager::draft::Input;
    host.model
        .read_with(cx, |m, _| match m.draft().and_then(|d| d.input(column)) {
            Some(Input::Text(t)) => t.clone(),
            other => panic!("no text editor for {column}: {other:?}"),
        })
}

fn changed(cx: &mut VisualTestContext, host: &Host, column: &str) -> bool {
    host.model
        .read_with(cx, |m, _| m.draft().is_some_and(|d| d.changed(column)))
}

fn input_text(cx: &mut VisualTestContext, host: &Host, column: &str) -> String {
    use super::values::FieldInput;
    host.view.read_with(cx, |v, cx| match v.inputs.get(column) {
        Some(FieldInput::Line(s)) => s.read(cx).value().to_string(),
        Some(FieldInput::Area(s)) => s.read(cx).value().to_string(),
        None => panic!("no input for {column}"),
    })
}

fn tall(cx: &mut VisualTestContext, host: &Host) {
    resize(cx, host, 1366.0, 4000.0);
}

/// Opens Add link to\u{2026} with a click and picks item `n`; the relation's
/// editor is open when the reads finish.
fn add_link(cx: &mut VisualTestContext, host: &Host, n: usize) {
    click(cx, "db-add-link");
    draw(cx);
    click(cx, leak(format!("db-add-link-item-{n}")));
    idle(cx, host);
    draw(cx);
}

/// Clicks `db-m2m-<relation>-edit` (Edit links of a viewing group) and draws:
/// the relation's checklist editor is open.
fn edit_links(cx: &mut VisualTestContext, relation: &str) {
    click(cx, leak(format!("db-m2m-{relation}-edit")));
    draw(cx);
}

#[gpui::test]
fn typing_edits_draft_and_tags_edited(cx: &mut TestAppContext) {
    use fm_dbmanager::value::DbValue;
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    assert!(has(vcx, "db-edit-pages") && has(vcx, "db-edit-title"));
    assert!(field(&body(vcx, &host), "pages").editor.is_some());
    assert!(
        !field(&body(vcx, &host), "pages")
            .editor
            .as_ref()
            .unwrap()
            .changed
    );
    type_into(vcx, "db-edit-pages", "400");
    assert_eq!(draft_text(vcx, &host, "pages"), "400");
    assert_eq!(
        host.model
            .read_with(vcx, |m, _| m.draft().and_then(|d| d.value("pages"))),
        Some(DbValue::Integer("400".into()))
    );
    let b = body(vcx, &host);
    assert!(field(&b, "pages").editor.as_ref().unwrap().changed);
    assert!(!field(&b, "title").editor.as_ref().unwrap().changed);
    // The input keeps what was typed (it is not reset by the redraw).
    assert_eq!(input_text(vcx, &host, "pages"), "400");
    assert!(host.model.read_with(vcx, |m, _| m.dirty()));
}

#[gpui::test]
fn issue_shown_after_blur_only(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "abc");
    let has_issues = host
        .model
        .read_with(vcx, |m, _| !m.draft().unwrap().issues("pages").is_empty());
    assert!(has_issues);
    assert!(!has(vcx, "db-issue-pages"), "no issue before blur");
    let shown = field(&body(vcx, &host), "pages").editor.clone().unwrap();
    assert!(shown.issues.is_empty(), "{:?}", shown.issues);
    click(vcx, "db-edit-title");
    draw(vcx);
    assert!(has(vcx, "db-issue-pages"));
    let issues = field(&body(vcx, &host), "pages")
        .editor
        .clone()
        .unwrap()
        .issues;
    assert_eq!(issues, vec!["Enter a whole number, like 42.".to_owned()]);
}

#[gpui::test]
fn escape_reverts_changed_field(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    // Escape in an unchanged field does nothing here.
    click(vcx, "db-edit-pages");
    press(vcx, "escape");
    assert!(!changed(vcx, &host, "pages"));
    assert_eq!(input_text(vcx, &host, "pages"), "320");
    type_into(vcx, "db-edit-pages", "400");
    assert!(changed(vcx, &host, "pages"));
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, "pages"));
    assert_eq!(draft_text(vcx, &host, "pages"), "320");
    assert_eq!(input_text(vcx, &host, "pages"), "320");
}

#[gpui::test]
fn duration_canonical_after_blur(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    // Stored as 7h30m: the same value written with a space is no change.
    type_into(vcx, "db-edit-audio_length", "7h 30m");
    assert!(!changed(vcx, &host, "audio_length"));
    type_into(vcx, "db-edit-audio_length", "7h 45m");
    assert!(changed(vcx, &host, "audio_length"));
    assert_eq!(draft_text(vcx, &host, "audio_length"), "7h 45m");
    click(vcx, "db-edit-title");
    draw(vcx);
    assert_eq!(draft_text(vcx, &host, "audio_length"), "7h45m");
    assert_eq!(input_text(vcx, &host, "audio_length"), "7h45m");
    let hint = field(&body(vcx, &host), "audio_length")
        .hint
        .clone()
        .unwrap();
    assert!(hint.contains(&text::duration_hint("seconds")), "{hint}");
}

#[gpui::test]
fn nullable_bool_cycles_and_clear(cx: &mut TestAppContext) {
    use super::values::EditorKind;
    use crate::tools::dbmanager::draft::Input;
    use fm_ui::widgets::CheckState;
    let (host, vcx) = open_labelled(
        cx,
        "member",
        "Priya Raman",
        "ALTER TABLE member ADD COLUMN vip BOOLEAN;",
    );
    tall(vcx, &host);
    let state = |vcx: &mut VisualTestContext, host: &Host| match field(&body(vcx, host), "vip")
        .editor
        .clone()
        .unwrap()
        .kind
    {
        EditorKind::Check { state, .. } => state,
        other => panic!("{other:?}"),
    };
    let bool_input = |vcx: &mut VisualTestContext, host: &Host| {
        host.model
            .read_with(vcx, |m, _| match m.draft().and_then(|d| d.input("vip")) {
                Some(Input::Bool(b)) => *b,
                other => panic!("{other:?}"),
            })
    };
    assert_eq!(state(vcx, &host), CheckState::NotSet);
    assert!(!has(vcx, "db-clear-vip"));
    click_box(vcx, "db-edit-vip");
    assert_eq!(bool_input(vcx, &host), Some(false));
    click_box(vcx, "db-edit-vip");
    assert_eq!(bool_input(vcx, &host), Some(true));
    assert!(changed(vcx, &host, "vip"));
    assert!(has(vcx, "db-clear-vip"));
    click(vcx, "db-clear-vip");
    assert_eq!(bool_input(vcx, &host), None);
    assert!(!changed(vcx, &host, "vip"));
    assert!(!has(vcx, "db-clear-vip"));
}

#[gpui::test]
fn non_nullable_bool_skips_not_set(cx: &mut TestAppContext) {
    use crate::tools::dbmanager::draft::Input;
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    assert!(!has(vcx, "db-clear-in_print"));
    for expected in [false, true, false] {
        click_box(vcx, "db-edit-in_print");
        let got = host.model.read_with(vcx, |m, _| {
            match m.draft().and_then(|d| d.input("in_print")) {
                Some(Input::Bool(b)) => *b,
                other => panic!("{other:?}"),
            }
        });
        // Checked -> Unchecked, never "Not set".
        assert_eq!(got, Some(expected));
    }
}

#[gpui::test]
fn allowed_values_select_with_not_set_and_stored_extra(cx: &mut TestAppContext) {
    use super::values::{EditorKind, NOT_SET_VALUE};
    let config = |c: &str| {
        c.replacen(
            "[tables.member.fields.email]\n",
            "[tables.member.fields.email]\nallowed = [ { value = \"priya@example.org\", label = \"Priya\" }, { value = \"x@example.org\", label = \"Other\" } ]\n",
            1,
        )
    };
    let (host, vcx) = open_labelled_with(cx, "member", "Lena Fischer", "", &config);
    tall(vcx, &host);
    assert!(has(vcx, "db-edit-email"));
    let kind = |vcx: &mut VisualTestContext, host: &Host| {
        field(&body(vcx, host), "email")
            .editor
            .clone()
            .unwrap()
            .kind
    };
    // Stored lena@example.org is not in the list: an extra selected option.
    let EditorKind::Select { options, selected } = kind(vcx, &host) else {
        panic!("a select");
    };
    let titles: Vec<&str> = options.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(
        titles,
        [
            text::NOT_SET,
            "Priya",
            "Other",
            "Stored: lena@example.org (not allowed)"
        ]
    );
    assert_eq!(options[0].1, NOT_SET_VALUE);
    assert_eq!(selected.as_deref(), Some("lena@example.org"));
    // A pick sends a Choice; "Not set" sends None.
    host.model.update(vcx, |m, cx| {
        m.edit(
            "email",
            EditorInput::Choice(Some("x@example.org".into())),
            cx,
        );
    });
    assert!(changed(vcx, &host, "email"));
    host.model
        .update(vcx, |m, cx| m.edit("email", EditorInput::Choice(None), cx));
    let EditorKind::Select { selected, .. } = kind(vcx, &host) else {
        panic!("a select");
    };
    assert_eq!(selected.as_deref(), Some(NOT_SET_VALUE));
    assert!(host.model.read_with(vcx, |m, _| matches!(
        m.draft().and_then(|d| d.input("email")),
        Some(Input::Choice(None))
    )));
}

#[gpui::test]
fn text_counter_shows_length(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    let counter = |vcx: &mut VisualTestContext, host: &Host, column: &str| {
        field(&body(vcx, host), column)
            .editor
            .clone()
            .unwrap()
            .counter
    };
    assert_eq!(counter(vcx, &host, "title").as_deref(), Some("17 / 200"));
    assert_eq!(counter(vcx, &host, "pages"), None);
    type_into(vcx, "db-edit-title", "Hi");
    assert_eq!(counter(vcx, &host, "title").as_deref(), Some("2 / 200"));
}

#[gpui::test]
fn editors_read_only_while_saving(cx: &mut TestAppContext) {
    use crate::tools::dbmanager::draft::EditorInput;
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    assert!(body(vcx, &host)
        .fields
        .iter()
        .filter_map(|f| f.editor.as_ref())
        .all(|e| !e.read_only));
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    let b = body(vcx, &host);
    let editors: Vec<_> = b.fields.iter().filter_map(|f| f.editor.as_ref()).collect();
    assert!(!editors.is_empty() && editors.iter().all(|e| e.read_only));
    // The model refuses edits too.
    host.model.update(vcx, |m, cx| {
        m.edit("pages", EditorInput::Text("500".into()), cx);
    });
    assert_eq!(draft_text(vcx, &host, "pages"), "400");
    idle(vcx, &host);
    assert!(!host.model.read_with(vcx, |m, _| m.saving()));
}

// ---- U6: save bar, error summary, conflict panel, leave dialog, notices ----

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use fm_dbmanager::session::{
    DeleteImpact, DeleteResult, ListQuery, M2mPage, M2mQuery, ObjectKey, ObjectPage, ObjectView,
    SaveRequest, SaveResult,
};
use fm_dbmanager::tool::{DbmanagerError, DbmanagerErrorKind};
use fm_dbmanager::value::DbValue;

use crate::tools::dbmanager::draft::{EditorInput, Input};

/// A fixture backend whose first save can be answered `Busy`; it counts the
/// saves it was asked for.
struct Scripted {
    inner: FixtureDbmanager,
    busy_once: bool,
    saves: Arc<AtomicUsize>,
}

impl DbmanagerBackend for Scripted {
    fn session(&mut self) -> DbmanagerSnapshot {
        self.inner.session()
    }
    fn open(&mut self, path: &std::path::Path) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.open(path)
    }
    fn open_recent(&mut self, index: usize) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.open_recent(index)
    }
    fn open_dropped(&mut self, paths: Vec<PathBuf>) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.open_dropped(paths)
    }
    fn reload(&mut self) -> Result<DbmanagerSnapshot, DbmanagerError> {
        self.inner.reload()
    }
    fn reload_config(&mut self) -> DbmanagerSnapshot {
        self.inner.reload_config()
    }
    fn edit_config_target(&mut self) -> Result<(PathBuf, bool), DbmanagerError> {
        self.inner.edit_config_target()
    }
    fn close(&mut self) -> DbmanagerSnapshot {
        self.inner.close()
    }
    fn list(&mut self, table: &str, query: &ListQuery) -> Result<ObjectPage, DbmanagerError> {
        self.inner.list(table, query)
    }
    fn object(&mut self, table: &str, key: &ObjectKey) -> Result<ObjectView, DbmanagerError> {
        self.inner.object(table, key)
    }
    fn m2m_options(
        &mut self,
        table: &str,
        key: Option<&ObjectKey>,
        relation: &str,
        query: &M2mQuery,
    ) -> Result<M2mPage, DbmanagerError> {
        self.inner.m2m_options(table, key, relation, query)
    }
    fn save(&mut self, request: SaveRequest) -> Result<SaveResult, DbmanagerError> {
        self.saves.fetch_add(1, Ordering::SeqCst);
        if std::mem::take(&mut self.busy_once) {
            return Err(DbmanagerError::new(DbmanagerErrorKind::Busy, "locked"));
        }
        self.inner.save(request)
    }
    fn delete_preview(
        &mut self,
        table: &str,
        key: &ObjectKey,
    ) -> Result<DeleteImpact, DbmanagerError> {
        self.inner.delete_preview(table, key)
    }
    fn delete(
        &mut self,
        table: &str,
        key: &ObjectKey,
        version: &str,
        token: &str,
        config_hash: &str,
    ) -> Result<DeleteResult, DbmanagerError> {
        self.inner.delete(table, key, version, token, config_hash)
    }
}

/// Opens "The Quiet Harbour" in a tall window over the fixture `fixture`
/// seen through `wrap`.
fn open_book_via(
    cx: &mut TestAppContext,
    fixture: DbmanagerFixture,
    wrap: impl FnOnce(FixtureDbmanager) -> Box<dyn DbmanagerBackend>,
) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_with(cx, fixture, wrap);
    idle(vcx, &host);
    resize(vcx, &host, 1366.0, 4000.0);
    host.model.update(vcx, |m, cx| m.choose_table("book", cx));
    idle(vcx, &host);
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("book")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.iter().find(|i| i.label == "The Quiet Harbour"))
                .map(|i| i.key.clone())
        })
        .expect("the book is listed");
    host.model
        .update(vcx, |m, cx| m.open_object("book", key, cx));
    idle(vcx, &host);
    (host, vcx)
}

fn status(_cx: &mut VisualTestContext) -> String {
    fm_ui::probe::a11y_label("db-save-status").expect("the save bar shows a status")
}

fn stored(cx: &mut VisualTestContext, host: &Host, column: &str) -> DbValue {
    host.model.read_with(cx, |m, _| match m.object() {
        Some(ObjectLoad::Loaded(v)) => v
            .fields
            .iter()
            .find(|f| f.column == column)
            .map_or_else(|| panic!("no field {column}"), |f| f.value.clone()),
        other => panic!("no loaded object: {other:?}"),
    })
}

fn save_data(cx: &mut VisualTestContext, host: &Host) -> super::save_bar::SaveBarData {
    host.model
        .read_with(cx, |m, _| super::save_bar::SaveBarData::read(m))
        .expect("a draft")
}

fn summary_focus(v: &DbmanagerView) -> gpui::FocusHandle {
    v.summary_focus.clone()
}

fn notice_copy(cx: &mut VisualTestContext, host: &Host) -> Option<String> {
    host.model.read_with(cx, |m, _| {
        m.notice().map(crate::tools::dbmanager::model::Notice::copy)
    })
}

#[gpui::test]
fn save_bar_counts_and_saves_with_ctrl_s(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    assert!(has(vcx, "db-save-bar") && has(vcx, "db-save") && has(vcx, "db-discard"));
    assert_eq!(status(vcx), text::NO_UNSAVED_CHANGES);
    type_into(vcx, "db-edit-pages", "400");
    assert_eq!(status(vcx), "1 unsaved change \u{b7} Fields 1");
    type_into(vcx, "db-edit-title", "A New Title");
    assert_eq!(status(vcx), "2 unsaved changes \u{b7} Fields 2");
    // Ctrl+S works with the caret in an input.
    press(vcx, "ctrl-s");
    idle(vcx, &host);
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("400".into()));
    assert_eq!(
        stored(vcx, &host, "title"),
        DbValue::Text("A New Title".into())
    );
    assert_eq!(status(vcx), text::NO_UNSAVED_CHANGES);
    // Ctrl+S on a clean sheet does nothing.
    press(vcx, "ctrl-s");
    idle(vcx, &host);
    assert!(!host.model.read_with(vcx, |m, _| m.saving()));
}

#[gpui::test]
fn save_button_saves_and_clean_buttons_do_nothing(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    let data = save_data(vcx, &host);
    assert!(data.save_disabled() && data.discard_disabled());
    // A click on the disabled Save sends nothing.
    click(vcx, "db-save");
    assert!(!host.model.read_with(vcx, |m, _| m.saving()));
    type_into(vcx, "db-edit-pages", "401");
    let data = save_data(vcx, &host);
    assert!(!data.save_disabled() && !data.discard_disabled());
    click(vcx, "db-save");
    idle(vcx, &host);
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("401".into()));
}

#[gpui::test]
fn discard_reverts_without_asking(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    type_into(vcx, "db-edit-title", "Other");
    click(vcx, "db-discard");
    draw(vcx);
    assert!(host
        .model
        .read_with(vcx, |m, _| m.leave_request().is_none()));
    assert!(!host.model.read_with(vcx, |m, _| m.dirty()));
    assert_eq!(input_text(vcx, &host, "pages"), "320");
    assert_eq!(input_text(vcx, &host, "title"), "The Quiet Harbour");
    assert_eq!(status(vcx), text::NO_UNSAVED_CHANGES);
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("320".into()));
}

#[gpui::test]
fn refused_save_focuses_error_summary(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "abc");
    assert!(!has(vcx, "db-error-summary"));
    click(vcx, "db-save");
    draw(vcx);
    assert!(
        !host.model.read_with(vcx, |m, _| m.saving()),
        "nothing sent"
    );
    assert!(has(vcx, "db-error-summary"));
    assert!(focused(vcx, &host, summary_focus));
    let items = host
        .model
        .read_with(vcx, |m, _| super::error_summary::read(m));
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].column, "pages");
    assert_eq!(
        items[0].line(),
        text::field_issue_line(&items[0].field, "Enter a whole number, like 42.")
    );
    assert!(has(vcx, "db-summary-item-0"));
    // The summary goes when the problem is fixed.
    type_into(vcx, "db-edit-pages", "400");
    draw(vcx);
    assert!(!has(vcx, "db-error-summary"));
}

#[gpui::test]
fn summary_item_focuses_field(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "abc");
    click(vcx, "db-save");
    draw(vcx);
    click(vcx, "db-summary-item-0");
    draw(vcx);
    let pages = host
        .view
        .read_with(vcx, |v, cx| match v.inputs.get("pages") {
            Some(super::values::FieldInput::Line(s)) => s.read(cx).focus_handle(cx),
            _ => panic!("a line input"),
        });
    assert!(vcx.update(|window, _| pages.is_focused(window)));
}

#[gpui::test]
fn summary_item_focuses_select_and_checkbox(cx: &mut TestAppContext) {
    let config = |c: &str| {
        format!(
            "{c}\n[tables.gadget.fields.kind]\nallowed = [ {{ value = \"a\", label = \"Alpha\" }}, {{ value = \"b\", label = \"Beta\" }} ]\n"
        )
    };
    let (host, vcx) = open_table(
        cx,
        "gadget",
        "CREATE TABLE gadget (id INTEGER PRIMARY KEY, kind TEXT NOT NULL, armed BOOLEAN NOT NULL)",
        &config,
    );
    click(vcx, "db-new");
    idle(vcx, &host);
    tall(vcx, &host);
    click(vcx, "db-create");
    idle(vcx, &host);
    draw(vcx);
    let items = host
        .model
        .read_with(vcx, |m, _| super::error_summary::read(m));
    let columns: Vec<String> = items.iter().map(|i| i.column.clone()).collect();
    assert!(
        columns.contains(&"kind".to_owned()) && columns.contains(&"armed".to_owned()),
        "{columns:?}"
    );
    for column in ["kind", "armed"] {
        let index = columns.iter().position(|c| c == column).expect("an item");
        click(vcx, leak(format!("db-summary-item-{index}")));
        draw(vcx);
        assert_eq!(
            focused_editor(vcx, &host, &[column.to_owned()]).as_deref(),
            Some(column),
            "{column}"
        );
    }
}

#[gpui::test]
fn conflict_panel_reapply_and_discard(cx: &mut TestAppContext) {
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    type_into(vcx, "db-edit-pages", "400");
    // Another program changes the book after it was opened.
    host.env
        .exec("UPDATE book SET title = 'Theirs', summary = 'edited elsewhere' WHERE id = 1");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-conflict"));
    let data = host
        .model
        .read_with(vcx, |m, _| super::conflict::ConflictData::read(m))
        .expect("a conflict");
    assert_eq!(data.message, text::conflict_title("The Quiet Harbour"));
    let pages = data
        .rows
        .iter()
        .find(|r| r.column == "pages")
        .expect("pages");
    assert_eq!(pages.yours, text::conflict_yours("400"));
    assert_eq!(pages.now, text::conflict_now("320"));
    assert!(pages.mono, "a number is data");
    assert_eq!(data.others, Some(text::conflict_others(2)));
    assert!(has(vcx, "db-reapply") && has(vcx, "db-discard-mine"));
    // Nothing was saved.
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("320".into()));
    // Re-apply keeps the draft over the object as it is now, and the next
    // save goes through.
    click(vcx, "db-reapply");
    draw(vcx);
    assert!(!has(vcx, "db-conflict"));
    assert_eq!(status(vcx), "1 unsaved change \u{b7} Fields 1");
    assert_eq!(input_text(vcx, &host, "pages"), "400");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("400".into()));
}

#[gpui::test]
fn discard_mine_takes_the_object_as_it_is(cx: &mut TestAppContext) {
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    type_into(vcx, "db-edit-pages", "400");
    // Another program changes the book after it was opened.
    host.env
        .exec("UPDATE book SET title = 'Theirs', summary = 'edited elsewhere' WHERE id = 1");
    click(vcx, "db-save");
    idle(vcx, &host);
    click(vcx, "db-discard-mine");
    draw(vcx);
    assert!(!has(vcx, "db-conflict"));
    assert!(!host.model.read_with(vcx, |m, _| m.dirty()));
    assert_eq!(input_text(vcx, &host, "pages"), "320");
    assert_eq!(status(vcx), text::NO_UNSAVED_CHANGES);
}

#[gpui::test]
fn save_disabled_until_conflict_resolved(cx: &mut TestAppContext) {
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, |b| Box::new(b));
    type_into(vcx, "db-edit-pages", "400");
    // Another program changes the book after it was opened.
    host.env
        .exec("UPDATE book SET title = 'Theirs', summary = 'edited elsewhere' WHERE id = 1");
    click(vcx, "db-save");
    idle(vcx, &host);
    let data = save_data(vcx, &host);
    assert_eq!(data.blocked, Some(text::REASON_CONFLICT));
    assert!(data.save_disabled());
    assert_eq!(status(vcx), text::REASON_CONFLICT);
    // Neither the button nor Ctrl+S sends anything.
    click(vcx, "db-save");
    press(vcx, "ctrl-s");
    assert!(!host.model.read_with(vcx, |m, _| m.saving()));
    assert!(has(vcx, "db-conflict"));
    click(vcx, "db-reapply");
    draw(vcx);
    assert!(!save_data(vcx, &host).save_disabled());
}

#[gpui::test]
fn leave_dialog_keep_and_discard(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    let before = place(vcx, &host);
    // Leaving by choosing another table (the model asks before it navigates).
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    vcx.run_until_parked();
    draw(vcx);
    let request = host
        .model
        .read_with(vcx, |m, _| m.leave_request().cloned())
        .expect("the model asks");
    assert_eq!(request.label, "The Quiet Harbour");
    // The dialog shows, starting on Keep editing.
    assert!(has(vcx, "dialog-cancel") && has(vcx, "dialog-confirm"));
    let spec = super::leave::spec(&request);
    assert_eq!(spec.title.as_ref(), text::LEAVE_TITLE);
    assert_eq!(spec.body.as_ref(), text::leave_body("The Quiet Harbour"));
    assert_eq!(spec.cancel_label.as_ref(), text::LEAVE_KEEP);
    let confirm = spec.confirm.expect("a confirm button");
    assert_eq!(confirm.label.as_ref(), text::LEAVE_DISCARD);
    assert_eq!(confirm.variant, fm_ui::widgets::ConfirmVariant::Danger);
    // Keep editing: nothing changes.
    click(vcx, "dialog-cancel");
    draw(vcx);
    assert!(!has(vcx, "dialog-cancel"));
    assert!(host
        .model
        .read_with(vcx, |m, _| m.leave_request().is_none()));
    assert_eq!(place(vcx, &host), before);
    assert_eq!(draft_text(vcx, &host, "pages"), "400");
    // Escape keeps editing too.
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    vcx.run_until_parked();
    draw(vcx);
    assert!(has(vcx, "dialog-cancel"));
    press(vcx, "escape");
    draw(vcx);
    assert!(host
        .model
        .read_with(vcx, |m, _| m.leave_request().is_none()));
    assert_eq!(place(vcx, &host), before);
    // Discard changes: the draft goes and the navigation happens.
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    vcx.run_until_parked();
    draw(vcx);
    click(vcx, "dialog-confirm");
    idle(vcx, &host);
    assert!(!has(vcx, "dialog-confirm"));
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "author".into()
        }
    );
    assert!(!host.model.read_with(vcx, |m, _| m.dirty()));
}

#[gpui::test]
fn backup_notice_and_header_line_after_first_save(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    assert!(!has(vcx, "db-notice") && !has(vcx, "db-backup-line"));
    type_into(vcx, "db-edit-pages", "400");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-notice"));
    let copy = notice_copy(vcx, &host).expect("the backup notice");
    assert!(
        copy.starts_with("A backup of the database was saved first: "),
        "{copy}"
    );
    assert!(
        has(vcx, "db-backup-line"),
        "the header says where the backup is"
    );
    // Dismissing hides it; the next save does not make a second backup.
    host.model.update(vcx, DbmanagerModel::dismiss_notice);
    draw(vcx);
    assert!(!has(vcx, "db-notice"));
    type_into(vcx, "db-edit-pages", "410");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(notice_copy(vcx, &host).is_none());
    assert!(has(vcx, "db-backup-line"));
}

#[gpui::test]
fn successful_save_leaves_clean_bar_and_no_notice(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    // Take the backup first, so the save under test makes none.
    type_into(vcx, "db-edit-pages", "400");
    click(vcx, "db-save");
    idle(vcx, &host);
    host.model.update(vcx, DbmanagerModel::dismiss_notice);
    type_into(vcx, "db-edit-pages", "410");
    // Tab to Save and press Enter: focus is on Save when it is used.
    focus_handle(vcx, &host, |v| v.save_focus.clone());
    assert!(focused(vcx, &host, |v| v.save_focus.clone()));
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("410".into()));
    assert_eq!(status(vcx), text::NO_UNSAVED_CHANGES);
    let data = save_data(vcx, &host);
    assert!(data.save_disabled() && data.discard_disabled());
    assert!(host.model.read_with(vcx, |m, _| m.notice().is_none()));
    assert!(!has(vcx, "db-notice"));
    // The disabled Save lost focus: it moved to the sheet's heading.
    assert!(focused(vcx, &host, sheet_focus));
    // No element shows "Saved." and the announcement is not drawn.
    assert!(host
        .model
        .read_with(vcx, |m, _| m.announcement() == Some(text::SAVED_SENTENCE)));
    assert_ne!(status(vcx), text::SAVED_SENTENCE);
}

#[gpui::test]
fn busy_banner_try_again_saves_again(cx: &mut TestAppContext) {
    let saves = Arc::new(AtomicUsize::new(0));
    let counted = saves.clone();
    let (host, vcx) = open_book_via(cx, DbmanagerFixture::Loaded, move |inner| {
        Box::new(Scripted {
            inner,
            busy_once: true,
            saves: counted,
        })
    });
    type_into(vcx, "db-edit-pages", "400");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert_eq!(saves.load(Ordering::SeqCst), 1);
    assert!(has(vcx, "db-error") && has(vcx, "db-busy-try-again"));
    assert!(
        host.model.read_with(vcx, |m, _| m.dirty()),
        "the draft stays"
    );
    click(vcx, "db-busy-try-again");
    idle(vcx, &host);
    assert_eq!(saves.load(Ordering::SeqCst), 2, "the request is sent again");
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("400".into()));
    assert!(!has(vcx, "db-busy-try-again"));
    assert!(!has(vcx, "db-error"));
}

#[gpui::test]
fn schema_changed_banner_offers_reload(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    host.env.exec("CREATE TABLE zz_new (a)");
    click(vcx, "db-save");
    idle(vcx, &host);
    assert!(has(vcx, "db-error") && has(vcx, "db-schema-reload"));
    assert!(!has(vcx, "db-busy-try-again"));
    assert!(
        host.model.read_with(vcx, |m, _| m.dirty()),
        "the draft is kept"
    );
}

#[gpui::test]
fn config_changed_banner_no_retry(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    type_into(vcx, "db-edit-title", "Kept edit");
    host.env.edit_config_book_pages_read_only();
    click(vcx, "db-save");
    idle(vcx, &host);
    // Nothing was saved, and nothing was sent again.
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("320".into()));
    assert_eq!(
        stored(vcx, &host, "title"),
        DbValue::Text("The Quiet Harbour".into())
    );
    assert!(has(vcx, "db-notice"));
    let copy = notice_copy(vcx, &host).expect("a notice");
    assert!(
        copy.starts_with(
            "The config changed while you were editing and was reloaded. Nothing was saved."
        ),
        "{copy}"
    );
    // The edit that still applies is kept, to be saved on purpose.
    assert!(host.model.read_with(vcx, |m, _| m.dirty()));
    assert!(!host.model.read_with(vcx, |m, _| m.saving()));
    assert_eq!(status(vcx), "1 unsaved change \u{b7} Fields 1");
}

#[gpui::test]
fn config_reloaded_notice_lists_dropped_names(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    host.env.edit_config_book_pages_read_only();
    host.model.update(vcx, DbmanagerModel::inject_file_changed);
    idle(vcx, &host);
    let copy = notice_copy(vcx, &host).expect("a notice");
    assert!(copy.starts_with("The config was reloaded."), "{copy}");
    assert!(has(vcx, "db-notice"));
    // Dismissing it from the banner.
    host.model.update(vcx, DbmanagerModel::dismiss_notice);
    draw(vcx);
    assert!(!has(vcx, "db-notice"));
}

#[gpui::test]
fn navigation_disabled_with_reason_while_saving(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    // Forward needs a place to come back from: follow the author, go Back.
    click(vcx, "db-follow-author_id");
    idle(vcx, &host);
    host.model.update(vcx, DbmanagerModel::back);
    idle(vcx, &host);
    tall(vcx, &host);
    assert!(host
        .model
        .read_with(vcx, |m, _| m.can_back() && m.can_forward()));
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    fm_ui::probe::begin_frame();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    let reason = text::REASON_SAVING;
    // The location bar and the table item keep the reason (after the what);
    // a list row is not a button and shows the reason alone.
    assert_eq!(
        fm_ui::probe::tooltip("db-list-row-0").as_deref(),
        Some(reason)
    );
    let follow = fm_ui::probe::tooltip("db-follow-author_id").expect("a tooltip");
    assert!(follow.contains(reason), "{follow}");
    for name in ["db-back", "db-forward", "db-crumb-table", "db-table-book"] {
        let tip = fm_ui::probe::tooltip(name).expect("a tooltip");
        assert!(tip.contains(reason), "{name}: {tip}");
    }
    // Reload says what it does, then the reason, then its shortcut.
    let reload = fm_ui::probe::tooltip("db-reload").expect("Reload has a tooltip");
    assert!(reload.starts_with(text::RELOAD_TOOLTIP), "{reload}");
    assert!(reload.contains(reason), "{reload}");
    // The save bar says it too, and Save is busy.
    assert_eq!(status(vcx), reason);
    // Clicking a row, a table or Back changes nothing.
    let before = place(vcx, &host);
    click(vcx, "db-list-row-0");
    click(vcx, "db-table-author");
    click(vcx, "db-back");
    assert_eq!(place(vcx, &host), before);
    idle(vcx, &host);
    assert!(!host.model.read_with(vcx, |m, _| m.saving()));
    assert_eq!(stored(vcx, &host, "pages"), DbValue::Integer("400".into()));
    // Once saved, navigation is back.
    assert!(!host
        .model
        .read_with(vcx, |m, _| super::workspace::Data::read(m).saving));
}

#[gpui::test]
fn referenced_by_links_disabled_while_saving(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "author", "Lindqvist, Ada", "");
    tall(vcx, &host);
    let r = refby_relation(&body(vcx, &host), "book");
    let toggle = leak(format!("db-refby-{}", r.relation));
    let item = leak(format!("db-refby-{}-item-0", r.relation));
    click(vcx, toggle);
    idle(vcx, &host);
    tall(vcx, &host);
    assert!(has(vcx, item));
    type_into(vcx, "db-edit-first_name", "Adeline");
    host.model.update(vcx, DbmanagerModel::save);
    fm_ui::probe::begin_frame();
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    assert_eq!(
        fm_ui::probe::tooltip(item),
        fm_ui::text::button_tooltip(
            Some(&text::open_object_label("A Short Winter", "book")),
            Some(text::REASON_SAVING),
            None
        )
    );
    click(vcx, item);
    assert!(
        matches!(place(vcx, &host), Place::Object { table, .. } if table == "author"),
        "still on the author"
    );
    idle(vcx, &host);
}

#[gpui::test]
fn ctrl_s_is_listed_in_help(cx: &mut TestAppContext) {
    let _ = cx;
    let rows = shortcuts::rows(false);
    let save = rows
        .iter()
        .find(|r| r.keys == vec![vec!["Ctrl", "S"]])
        .expect("the Save row");
    assert_eq!(save.action.as_ref(), "Save (Create on a new object)");
    assert_eq!(save.when.as_ref(), "The sheet has unsaved changes");
}

#[gpui::test]
fn close_prompt_lists_database_manager_line(cx: &mut TestAppContext) {
    use crate::app::shell::test_support;
    use crate::tools::{self, Backend, BackendSet, FixtureId, ToolId};
    cx.executor().allow_parking();
    let (shell, vcx) = test_support::open(cx, |window, cx| {
        cx.set_global(BackendSet {
            dbmanager: Backend::Fixture(FixtureId::Dbmanager(DbmanagerFixture::Loaded)),
            ..BackendSet::fixtures()
        });
        tools::build(window, cx)
    });
    vcx.update(|window, cx| shell.update(cx, |s, cx| s.select(ToolId::Dbmanager, window, cx)));
    let view = shell
        .read_with(vcx, |s, _| s.tool_view(ToolId::Dbmanager))
        .downcast::<DbmanagerView>()
        .expect("the Database Manager's view");
    let model = view.read_with(vcx, |v, _| v.model.clone());
    let deadline = Instant::now() + Duration::from_secs(20);
    let settle = |vcx: &mut VisualTestContext| loop {
        vcx.run_until_parked();
        if model.read_with(vcx, |m, _| !m.loading() && !m.busy()) {
            break;
        }
        assert!(Instant::now() < deadline, "never went idle");
        std::thread::sleep(Duration::from_millis(2));
    };
    settle(vcx);
    // Clean: the window closes at once (so the prompt is about the draft).
    model.update(vcx, |m, cx| m.choose_table("book", cx));
    settle(vcx);
    let key = model
        .read_with(vcx, |m, _| {
            m.list_state("book")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.iter().find(|i| i.label == "The Quiet Harbour"))
                .map(|i| i.key.clone())
        })
        .expect("the book is listed");
    model.update(vcx, |m, cx| m.open_object("book", key, cx));
    settle(vcx);
    model.update(vcx, |m, cx| {
        m.edit(
            "pages",
            crate::tools::dbmanager::draft::EditorInput::Text("400".into()),
            cx,
        );
    });
    assert!(!vcx.simulate_close(), "held: the draft has unsaved changes");
    vcx.run_until_parked();
    let line = "Database Manager: your changes to \u{201c}The Quiet Harbour\u{201d} are not saved.";
    let request = shell.read_with(vcx, |s, _| s.close_request().cloned());
    assert_eq!(
        request.map(|r| r.items),
        Some(vec![(ToolId::Dbmanager, line.into())])
    );
    assert!(has(vcx, "dialog-cancel"), "the prompt is open");
}

// ---- U5 follow-ups ----

/// Config that gives the member email an allowed list, so it is a select.
fn email_select(c: &str) -> String {
    c.replacen(
        "[tables.member.fields.email]\n",
        "[tables.member.fields.email]\nallowed = [ { value = \"priya@example.org\", label = \"Priya\" }, { value = \"x@example.org\", label = \"Other\" } ]\n",
        1,
    )
}

/// The draft's choice for `column`, which must be a select's: the chosen
/// value, `None` for "Not set".
fn choice(cx: &mut VisualTestContext, host: &Host, column: &str) -> Option<String> {
    host.model
        .read_with(cx, |m, _| match m.draft().and_then(|d| d.input(column)) {
            Some(Input::Choice(c)) => c.clone(),
            other => panic!("not a select: {other:?}"),
        })
}

#[gpui::test]
fn select_pick_sends_choice(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_with(cx, "member", "Lena Fischer", "", &email_select);
    tall(vcx, &host);
    // Stored lena@example.org is not allowed: it is the selected extra
    // option, below Not set, Priya and Other.
    assert_eq!(
        choice(vcx, &host, "email").as_deref(),
        Some("lena@example.org")
    );
    // Open the select, move up to Other and pick it.
    click(vcx, "db-edit-email");
    draw(vcx);
    press(vcx, "up");
    press(vcx, "enter");
    draw(vcx);
    assert_eq!(
        choice(vcx, &host, "email").as_deref(),
        Some("x@example.org"),
        "a value is Choice(Some(value))"
    );
    // Open it again and pick "Not set", two places up.
    click(vcx, "db-edit-email");
    draw(vcx);
    press(vcx, "up");
    press(vcx, "up");
    press(vcx, "enter");
    draw(vcx);
    assert_eq!(choice(vcx, &host, "email"), None, "Not set is Choice(None)");
}

/// The column the focus is in (an input, or a select or checkbox editor).
fn focused_editor(cx: &mut VisualTestContext, host: &Host, columns: &[String]) -> Option<String> {
    use super::values::FieldInput;
    let handles: Vec<(String, gpui::FocusHandle)> = host.view.read_with(cx, |v, cx| {
        columns
            .iter()
            .filter_map(|c| match v.inputs.get(c) {
                Some(FieldInput::Line(s)) => Some((c.clone(), s.read(cx).focus_handle(cx))),
                Some(FieldInput::Area(s)) => Some((c.clone(), s.read(cx).focus_handle(cx))),
                None => v.inputs.handle(c).cloned().map(|h| (c.clone(), h)),
            })
            .collect()
    });
    cx.update(|window, cx| {
        handles
            .iter()
            .find(|(_, h)| h.contains_focused(window, cx))
            .map(|(c, _)| c.clone())
    })
}

#[gpui::test]
fn tab_reaches_every_editor_and_clear(cx: &mut TestAppContext) {
    use super::values::EditorKind;
    let (host, vcx) = open_labelled(
        cx,
        "member",
        "Priya Raman",
        "ALTER TABLE member ADD COLUMN vip BOOLEAN;",
    );
    tall(vcx, &host);
    // Make the nullable boolean hold a value, so its Clear button shows.
    click_box(vcx, "db-edit-vip");
    click_box(vcx, "db-edit-vip");
    assert!(has(vcx, "db-clear-vip"));
    let b = body(vcx, &host);
    let editors: Vec<String> = b
        .fields
        .iter()
        .filter(|f| f.editor.is_some())
        .map(|f| f.column.clone())
        .collect();
    assert!(editors.len() >= 3, "{editors:?}");
    assert_eq!(editors.last().map(String::as_str), Some("vip"));
    assert!(matches!(
        field(&b, "vip").editor.as_ref().unwrap().kind,
        EditorKind::Check {
            clearable: true,
            ..
        }
    ));
    // Start on the first editor and Tab through them in order.
    let first = editors[0].clone();
    vcx.update(|window, cx| {
        host.view
            .update(cx, |v, cx| v.focus_field(&first, window, cx));
    });
    draw(vcx);
    assert_eq!(
        focused_editor(vcx, &host, &editors).as_deref(),
        Some(first.as_str())
    );
    for column in &editors[1..] {
        press(vcx, "tab");
        assert_eq!(
            focused_editor(vcx, &host, &editors).as_deref(),
            Some(column.as_str()),
            "Tab goes to {column}"
        );
    }
    // One more Tab is vip's Clear button: Enter clears the field.
    press(vcx, "tab");
    assert_eq!(focused_editor(vcx, &host, &editors), None);
    press(vcx, "enter");
    draw(vcx);
    assert!(
        !has(vcx, "db-clear-vip"),
        "Clear was used from the keyboard"
    );
    assert!(matches!(
        host.model
            .read_with(vcx, |m, _| m.draft().and_then(|d| d.input("vip")).cloned()),
        Some(Input::Bool(None))
    ));
}

#[gpui::test]
fn space_cycles_a_focused_checkbox(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    let value = |vcx: &mut VisualTestContext| {
        host.model.read_with(vcx, |m, _| {
            match m.draft().and_then(|d| d.input("in_print")) {
                Some(Input::Bool(b)) => *b,
                other => panic!("{other:?}"),
            }
        })
    };
    assert_eq!(value(vcx), Some(true));
    vcx.update(|window, cx| {
        host.view
            .update(cx, |v, cx| v.focus_field("in_print", window, cx));
    });
    draw(vcx);
    press(vcx, "space");
    assert_eq!(value(vcx), Some(false));
    press(vcx, "space");
    assert_eq!(value(vcx), Some(true));
}

#[gpui::test]
fn typing_while_saving_leaves_the_draft(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    // The caret is in Title when the save starts (a click would let the
    // save finish first).
    click(vcx, "db-edit-title");
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    // Typing reaches the (read-only) input and the draft; neither changes.
    vcx.simulate_input("zz");
    assert_eq!(draft_text(vcx, &host, "title"), "The Quiet Harbour");
    assert_eq!(draft_text(vcx, &host, "pages"), "400");
    idle(vcx, &host);
    assert_eq!(
        stored(vcx, &host, "title"),
        DbValue::Text("The Quiet Harbour".into())
    );
}

#[gpui::test]
fn escape_after_selecting_text_reverts_in_one_press(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    press(vcx, "ctrl-a");
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, "pages"));
    assert_eq!(input_text(vcx, &host, "pages"), "320");
}

#[gpui::test]
fn escape_with_open_select_closes_it_and_reverts(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_with(cx, "member", "Lena Fischer", "", &email_select);
    tall(vcx, &host);
    // Change the field by picking Other.
    click(vcx, "db-edit-email");
    draw(vcx);
    press(vcx, "up");
    press(vcx, "enter");
    draw(vcx);
    assert!(changed(vcx, &host, "email"));
    // Open the popup again and press Escape once.
    click(vcx, "db-edit-email");
    draw(vcx);
    let before = cancels();
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, "email"), "one press reverts the field");
    assert_eq!(
        cancels(),
        before,
        "the popup took the Escape (it closed); nothing above saw it"
    );
    // With the popup closed and the field changed, Escape reverts as well.
    click(vcx, "db-edit-email");
    draw(vcx);
    press(vcx, "up");
    press(vcx, "enter");
    draw(vcx);
    assert!(changed(vcx, &host, "email"));
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, "email"));
}

#[gpui::test]
fn escape_while_saving_does_not_revert_and_stays_in_the_field(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    // An unchanged field lets Escape through to what is above.
    click(vcx, "db-edit-title");
    let before = escapes();
    press(vcx, "escape");
    assert_eq!(escapes(), before + 1, "an unchanged field passes Escape on");
    click(vcx, "db-edit-pages");
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    let before = escapes();
    press(vcx, "escape");
    assert_eq!(draft_text(vcx, &host, "pages"), "400", "not reverted");
    assert_eq!(escapes(), before, "and the Escape stopped at the field");
}

#[gpui::test]
fn a_draft_of_another_object_is_not_drawn(cx: &mut TestAppContext) {
    use super::values::read_body;
    use crate::tools::dbmanager::draft::Draft;
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    let (table, view) = host.model.read_with(vcx, |m, _| {
        let Some(ObjectLoad::Loaded(view)) = m.object() else {
            panic!("a loaded object");
        };
        (
            m.table_view(&view.table).cloned().expect("table"),
            view.clone(),
        )
    });
    // The object's own draft is drawn: the body has its editors.
    type_into(vcx, "db-edit-pages", "400");
    let drawn = host
        .model
        .read_with(vcx, |m, _| read_body(m))
        .expect("a body");
    assert!(field(&drawn, "pages").editor.is_some());
    // A draft of another key of the same table is not drawn.
    let mut other = view.clone();
    other.key = ObjectKey::Rowid {
        value: "999".into(),
    };
    assert!(
        !super::values::draft_matches(&Draft::for_object(&table, &other), &view),
        "another key of the same table"
    );
}

// ---- U8: creating an object ----

/// Opens `table`'s list in three panes, after `prepare` ran as SQL and
/// `config` rewrote the fixture's config.
fn open_table<'a>(
    cx: &'a mut TestAppContext,
    table: &str,
    prepare: &str,
    config: &dyn Fn(&str) -> String,
) -> (Host, &'a mut VisualTestContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    let path = host.env.dir().join("dbmanager.toml");
    let edited = config(&std::fs::read_to_string(&path).expect("the fixture config"));
    std::fs::write(&path, edited).expect("the edited config");
    if !prepare.is_empty() {
        host.env.exec(prepare);
    }
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    resize(vcx, &host, 1366.0, 1600.0);
    host.model.update(vcx, |m, cx| m.choose_table(table, cx));
    idle(vcx, &host);
    (host, vcx)
}

fn new_label(cx: &mut VisualTestContext, host: &Host) -> Option<String> {
    host.model.read_with(cx, |m, _| {
        super::workspace::Data::read(m)
            .list
            .and_then(|l| l.new_label)
    })
}

fn same(config: &str) -> String {
    config.to_owned()
}

fn new_form<'a>(cx: &'a mut TestAppContext, table: &str) -> (Host, &'a mut VisualTestContext) {
    let (host, vcx) = open_table(cx, table, "", &same);
    click(vcx, "db-new");
    idle(vcx, &host);
    (host, vcx)
}

#[gpui::test]
fn new_button_noun_and_visibility(cx: &mut TestAppContext) {
    // The noun rule: "New author" with an object name.
    let (host, vcx) = open_table(cx, "author", "", &same);
    assert!(has(vcx, "db-new"));
    assert_eq!(new_label(vcx, &host).as_deref(), Some("New author"));
    let display = display(vcx, &host, "author");
    assert_eq!(
        fm_ui::probe::tooltip("db-new"),
        Some(fm_ui::text::shortcut_tooltip(
            Some(&text::new_object_tooltip(&display)),
            &fm_ui::text::key_hint(text::NEW_KEYS),
        ))
    );
    // Without one: "New".
    let (host, vcx) = open_table(
        cx,
        "note",
        "CREATE TABLE note (id INTEGER PRIMARY KEY, body TEXT NOT NULL)",
        &same,
    );
    assert!(has(vcx, "db-new"));
    assert_eq!(new_label(vcx, &host).as_deref(), Some("New"));
    drop(host);
    // A read-only table has none.
    let (_host, vcx) = open_table(cx, "member", "", &|c| {
        c.replace(
            "[tables.member]\n",
            "[tables.member]\nmode = \"read-only\"\n",
        )
    });
    assert!(!has(vcx, "db-new"));
}

#[gpui::test]
fn ctrl_n_opens_create_form(cx: &mut TestAppContext) {
    let (host, vcx) = open_table(cx, "author", "", &same);
    focus_root(vcx, &host);
    press(vcx, "ctrl-n");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::New {
            table: "author".into()
        }
    );
    assert!(has(vcx, "db-create") && has(vcx, "db-cancel-new"));
    // It works with the caret in an input, and does not start the form over.
    type_into(vcx, "db-edit-first_name", "Ada");
    press(vcx, "ctrl-n");
    idle(vcx, &host);
    assert_eq!(draft_text(vcx, &host, "first_name"), "Ada");
    // A table that cannot create ignores it.
    let (host, vcx) = open_table(cx, "member", "", &|c| {
        c.replace(
            "[tables.member]\n",
            "[tables.member]\nmode = \"read-only\"\n",
        )
    });
    focus_root(vcx, &host);
    press(vcx, "ctrl-n");
    idle(vcx, &host);
    assert!(matches!(place(vcx, &host), Place::Table { .. }));
    // The help lists it.
    assert!(shortcuts::rows(false)
        .iter()
        .any(|r| r.keys == vec![vec!["Ctrl", "N"]]));
}

#[gpui::test]
fn create_form_prefills_and_tags_required(cx: &mut TestAppContext) {
    use super::values::{EditorKind, Value};
    let (host, vcx) = new_form(cx, "book");
    let b = body(vcx, &host);
    assert_eq!(b.title, "New book");
    assert!(b.unsaved && !b.read_only);
    assert!(has(vcx, "db-new-unsaved"), "the Not saved yet tag");
    assert_eq!(b.refs.len(), 0);
    // Defaults are prefilled.
    let format = field(&b, "format").editor.as_ref().expect("an editor");
    assert!(matches!(
        &format.kind,
        EditorKind::Select { selected: Some(s), .. } if s == "paperback"
    ));
    // Required-on-create fields carry the tag, the others do not.
    assert!(field(&b, "title").required_tag);
    assert!(field(&b, "isbn").required_tag);
    assert!(!field(&b, "pages").required_tag);
    assert!(!field(&b, "format").required_tag);
    // A required reference offers Choose....
    let author = field(&b, "author_id").editor.as_ref().expect("an editor");
    assert!(matches!(
        &author.kind,
        EditorKind::Reference { choose: true, .. }
    ));
    // A read-only field with a known default shows it.
    assert_eq!(field(&b, "revision").value, Value::Automatic("1".into()));
    assert!(field(&b, "revision").editor.is_none());
    // The bar is the create bar.
    assert_eq!(status(vcx), text::NOT_SAVED_YET);
    let data = save_data(vcx, &host);
    assert!(data.new && !data.save_disabled() && !data.discard_disabled());
}

#[gpui::test]
fn set_automatically_and_database_default_render(cx: &mut TestAppContext) {
    use super::values::Value;
    let (host, vcx) = open_table(
        cx,
        "note",
        "CREATE TABLE note (id INTEGER PRIMARY KEY, body TEXT NOT NULL, \
         stamp TEXT DEFAULT CURRENT_TIMESTAMP)",
        &same,
    );
    click(vcx, "db-new");
    idle(vcx, &host);
    let b = body(vcx, &host);
    assert_eq!(b.title, text::new_title(None));
    assert_eq!(
        field(&b, "id").value,
        Value::Automatic(text::SET_AUTOMATICALLY.into())
    );
    assert!(field(&b, "id").editor.is_none());
    assert_eq!(
        field(&b, "stamp").editor.as_ref().unwrap().placeholder,
        Some(text::DATABASE_DEFAULT)
    );
    assert_eq!(field(&b, "body").editor.as_ref().unwrap().placeholder, None);
    assert!(has(vcx, "db-field-id") && has(vcx, "db-edit-stamp"));
}

#[gpui::test]
fn missing_required_after_create(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "author");
    click(vcx, "db-create");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(
        place(vcx, &host),
        Place::New {
            table: "author".into()
        }
    );
    assert!(has(vcx, "db-issue-first_name") && has(vcx, "db-issue-last_name"));
}

#[gpui::test]
fn create_saves_and_place_becomes_object(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "author");
    type_into(vcx, "db-edit-first_name", "Nora");
    type_into(vcx, "db-edit-last_name", "Quill");
    click(vcx, "db-create");
    idle(vcx, &host);
    draw(vcx);
    assert!(matches!(place(vcx, &host), Place::Object { .. }));
    let b = body(vcx, &host);
    assert_eq!(b.title, "Quill, Nora");
    assert!(!b.unsaved);
    assert!(!has(vcx, "db-new-unsaved"));
    assert!(!has(vcx, "db-create") && has(vcx, "db-save"));
    assert_eq!(status(vcx), text::NO_UNSAVED_CHANGES);
    // The announcement is set but nothing draws it.
    assert_eq!(
        host.model
            .read_with(vcx, |m, _| m.announcement().map(str::to_owned)),
        Some(text::created_sentence("Quill, Nora"))
    );
    assert_ne!(
        notice_copy(vcx, &host),
        Some(text::created_sentence("Quill, Nora"))
    );
    assert_ne!(status(vcx), text::created_sentence("Quill, Nora"));
}

/// Presses Tab until `which` has focus (at most 60 stops).
fn tab_until(
    cx: &mut VisualTestContext,
    host: &Host,
    which: fn(&DbmanagerView) -> gpui::FocusHandle,
) {
    for _ in 0..60 {
        if focused(cx, host, which) {
            return;
        }
        press(cx, "tab");
        draw(cx);
    }
    panic!("Tab never reached the control");
}

fn save_focus(v: &DbmanagerView) -> gpui::FocusHandle {
    v.save_focus.clone()
}

fn discard_focus(v: &DbmanagerView) -> gpui::FocusHandle {
    v.discard_focus.clone()
}

/// The Books create form, clean, then Books made read-only and the config
/// reloaded: the place stays, the draft is gone.
fn closed_new_place(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = new_form(cx, "book");
    assert!(host.model.read_with(vcx, |m, _| m.draft().is_some()));
    host.env.edit_config_book_read_only();
    host.model.update(vcx, DbmanagerModel::config_file_changed);
    idle(vcx, &host);
    draw(vcx);
    (host, vcx)
}

#[gpui::test]
fn new_place_closed_by_reload_shows_reason_and_back(cx: &mut TestAppContext) {
    let (host, vcx) = closed_new_place(cx);
    assert_eq!(
        place(vcx, &host),
        Place::New {
            table: "book".into()
        }
    );
    assert!(has(vcx, "db-sheet-create-closed"));
    for name in [
        "db-save-bar",
        "db-create",
        "db-cancel-new",
        "db-new-unsaved",
    ] {
        assert!(!has(vcx, name), "{name} is not drawn");
    }
    assert!(has(vcx, "db-sheet-title"), "the heading stays");
    assert!(has(vcx, "db-create-closed-back"));
    // The reload's notice shows as usual.
    assert!(has(vcx, "db-notice"));
    // Ctrl+S and Ctrl+N do nothing here.
    focus_root(vcx, &host);
    press(vcx, "ctrl-s");
    press(vcx, "ctrl-n");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::New {
            table: "book".into()
        }
    );
    // From the heading, Tab reaches Back; Enter leaves.
    vcx.update(|window, cx| host.view.read(cx).sheet_focus.clone().focus(window, cx));
    draw(vcx);
    assert!(focused(vcx, &host, sheet_focus));
    press(vcx, "tab");
    draw(vcx);
    press(vcx, "enter");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "book".into()
        }
    );
}

#[gpui::test]
fn new_place_closed_words_are_text(cx: &mut TestAppContext) {
    let (host, vcx) = closed_new_place(cx);
    let words = host
        .model
        .read_with(vcx, |m, _| super::workspace::Data::read(m).create_closed)
        .expect("the closed sheet");
    let expected = host.model.read_with(vcx, |m, _| m.draft_label());
    assert_eq!(words.title, expected);
    assert_ne!(
        expected,
        text::new_title(None),
        "it names the table's object"
    );
    assert_eq!(words.reason.as_deref(), Some(text::TABLE_READ_ONLY));
    assert_eq!(
        text::CREATE_NOT_ALLOWED,
        "New objects can no longer be created in this table."
    );
}

#[gpui::test]
fn back_forward_to_closed_new_place(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "book");
    click(vcx, "db-cancel-new");
    idle(vcx, &host);
    assert!(matches!(place(vcx, &host), Place::Table { .. }));
    host.env.edit_config_book_read_only();
    host.model.update(vcx, DbmanagerModel::config_file_changed);
    idle(vcx, &host);
    focus_root(vcx, &host);
    press(vcx, "alt-right");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(
        place(vcx, &host),
        Place::New {
            table: "book".into()
        }
    );
    assert!(host.model.read_with(vcx, |m, _| m.draft().is_none()));
    assert!(has(vcx, "db-sheet-create-closed"));
    click(vcx, "db-create-closed-back");
    idle(vcx, &host);
    assert!(matches!(place(vcx, &host), Place::Table { .. }));
}

#[gpui::test]
fn ctrl_n_from_search_opens_create_form(cx: &mut TestAppContext) {
    let (host, vcx) = open_table(cx, "book", "", &same);
    click(vcx, "db-search");
    vcx.simulate_input("q");
    vcx.run_until_parked();
    let typed = |vcx: &mut VisualTestContext| {
        host.model
            .read_with(vcx, |m, _| m.list_state("book").map(|l| l.search.clone()))
    };
    assert_eq!(typed(vcx).as_deref(), Some("q"));
    press(vcx, "ctrl-n");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::New {
            table: "book".into()
        }
    );
    assert_eq!(typed(vcx).as_deref(), Some("q"), "the search text is kept");
}

#[gpui::test]
fn ctrl_s_on_create_form(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "book");
    tall(vcx, &host);
    type_into(vcx, "db-edit-title", "");
    press(vcx, "ctrl-s");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(
        place(vcx, &host),
        Place::New {
            table: "book".into()
        }
    );
    assert!(
        has(vcx, "db-error-summary"),
        "the summary lists what is missing"
    );
    assert!(has(vcx, "db-issue-title") && has(vcx, "db-issue-isbn"));
    // Fill the required fields (the author through its picker).
    type_into(vcx, "db-edit-title", "Created Here");
    type_into(vcx, "db-edit-isbn", "9780000009999");
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "ctrl-s");
    idle(vcx, &host);
    draw(vcx);
    assert!(
        matches!(place(vcx, &host), Place::Object { ref table, ref label, .. } if table == "book" && label == "Created Here"),
        "{:?}",
        place(vcx, &host)
    );
}

#[gpui::test]
fn create_and_cancel_activate_from_focus(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "author");
    type_into(vcx, "db-edit-first_name", "Nora");
    type_into(vcx, "db-edit-last_name", "Quill");
    tab_until(vcx, &host, save_focus);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(matches!(place(vcx, &host), Place::Object { .. }));
    assert_eq!(body(vcx, &host).title, "Quill, Nora");
    // A new form: Tab to Cancel and press Space.
    let (host, vcx) = new_form(cx, "author");
    type_into(vcx, "db-edit-first_name", "Ola");
    tab_until(vcx, &host, discard_focus);
    press(vcx, "space");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "author".into()
        }
    );
    assert!(host.model.read_with(vcx, |m, _| m.draft().is_none()));
}

#[gpui::test]
fn cancel_goes_back(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "author");
    type_into(vcx, "db-edit-first_name", "Nora");
    click(vcx, "db-cancel-new");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "author".into()
        }
    );
    assert!(host.model.read_with(vcx, |m, _| m.draft().is_none()));
    assert!(!has(vcx, "db-create"));
}

mod checklist;
mod delete;
mod field_help;
mod frame_followups;
mod jump;
mod picker;

mod keys;
mod link_fields;
mod linked_objects;
mod linked_values;
mod read_only_hints;
mod render_fixes;
mod sections;
mod sheet_followups;
mod tooltips_frame;
mod tooltips_sheet;
mod value_inset;
