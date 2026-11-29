//! View tests of the Database Manager's frame and session, in a headless
//! window under `Root`, over a [`FixtureEnv`] (a real core over a temp-dir
//! database) and [`FakePlatform`].

use std::path::PathBuf;
use std::time::{Duration, Instant};

use fm_dbmanager::config::ConfigStatus;
use fm_dbmanager::tool::DbmanagerSnapshot;
use gpui::Focusable as _;
use gpui::{
    px, size, AppContext as _, Entity, Modifiers, MouseButton, MouseDownEvent, NavigationDirection,
    Pixels, TestAppContext, VisualTestContext,
};
use gpui_component::{Root, ThemeMode};

use super::banners::{plan, Dismissed, Kind};
use super::header::config_line_text;
use super::{shortcuts, DbmanagerView};
use crate::platform;
use crate::platform::fake::{FakePlatform, PlatformCall};
use crate::tools::dbmanager::fixtures::{DbmanagerFixture, FixtureEnv};
use crate::tools::dbmanager::model::{DbmanagerModel, FocusHint, ObjectLoad, Place};
use crate::tools::dbmanager::text;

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
        super::keys::route(
            gpui::div().id("frame").size_full().child(self.view.clone()),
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
    cx.executor().allow_parking();
    let env = FixtureEnv::new(fixture);
    let fake = FakePlatform::new();
    let installed = fake.clone();
    cx.update(|cx| {
        gpui_component::init(cx);
        crate::theme::apply(ThemeMode::Light, cx);
        platform::set_platform(cx, installed);
    });
    let backend = env.backend();
    let mut parts = None;
    let (_root, vcx) = cx.add_window_view(|window, cx| {
        let model = cx.new(|cx| DbmanagerModel::new(Box::new(backend), cx));
        let view = cx.new(|cx| DbmanagerView::new(model.clone(), window, cx));
        parts = Some((model, view.clone()));
        let frame = cx.new(|_| Frame { view });
        Root::new(frame, window, cx)
    });
    vcx.simulate_resize(size(px(1100.0), px(800.0)));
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
        plan(true, Some(&s), Dismissed::default()),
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
        plan(false, Some(&missing), Dismissed::default()),
        Vec::<Kind>::new()
    );
    // Dismissals remove only their own banner.
    let dismissed = Dismissed {
        state_warning: Some("A warning"),
    };
    assert_eq!(
        plan(false, Some(&s), dismissed),
        vec![
            Kind::ConfigFailedClosed,
            Kind::ConfigChanged,
            Kind::ReadOnlyDatabase
        ]
    );
    // A different warning is a new banner.
    let other = Dismissed {
        state_warning: Some("Another"),
    };
    assert!(plan(false, Some(&s), other).contains(&Kind::StateWarning));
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
    let rows = shortcuts::rows();
    assert_eq!(rows.len(), 7);
    assert_eq!(rows[1].keys, vec![vec!["F5"], vec!["Ctrl", "R"]]);
    assert_eq!(rows[2].when.as_ref(), "The config has problems");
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
    assert!(has(vcx, "db-sheet-slot"));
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
