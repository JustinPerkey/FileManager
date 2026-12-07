//! View tests of Edit config, the notices, the keyboard map and the shortcut
//! tooltips (U12), against the real view under the stand-in chrome.

use super::*;

use crate::app::dev_mode::DevMode;

fn toggle_dev(cx: &mut VisualTestContext) {
    cx.update(|_, cx| DevMode::toggle(cx));
    cx.run_until_parked();
    draw(cx);
}

fn opened_config(host: &Host) -> usize {
    host.platform
        .calls()
        .iter()
        .filter(|c| matches!(c, PlatformCall::OpenWithSystem(_)))
        .count()
}

pub(super) fn wait_for_opens(cx: &mut VisualTestContext, host: &Host, n: usize) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while opened_config(host) < n {
        cx.run_until_parked();
        assert!(Instant::now() < deadline, "the config was never opened");
        std::thread::sleep(Duration::from_millis(2));
    }
    cx.run_until_parked();
}

#[gpui::test]
fn edit_config_follows_dev_mode(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    assert!(!has(vcx, "db-edit-config"), "off at launch");
    toggle_dev(vcx);
    assert!(has(vcx, "db-edit-config"));
    // It comes after Close database.
    assert!(bounds(vcx, "db-close").right() <= bounds(vcx, "db-edit-config").left());
    // The empty state has the header's button too (the config is app-wide).
    close(vcx, &host);
    assert!(has(vcx, "db-edit-config"));
    toggle_dev(vcx);
    assert!(!has(vcx, "db-edit-config"));
    // Ctrl+E does nothing while it is off.
    focus_root(vcx, &host);
    press(vcx, "ctrl-e");
    idle(vcx, &host);
    assert_eq!(opened_config(&host), 0);
}

#[gpui::test]
fn edit_config_opens_with_system(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    toggle_dev(vcx);
    click(vcx, "db-edit-config");
    wait_for_opens(vcx, &host, 1);
    assert_eq!(
        host.platform.calls().last(),
        Some(&PlatformCall::OpenWithSystem(host.env.config.clone()))
    );
    // Ctrl+E opens it too.
    focus_root(vcx, &host);
    press(vcx, "ctrl-e");
    wait_for_opens(vcx, &host, 2);
}

#[gpui::test]
fn failed_closed_banner_offers_edit_config_in_dev_mode(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigFailClosed);
    assert!(has(vcx, "db-banner-config-closed"));
    assert!(!has(vcx, "db-config-closed-edit"), "not outside dev mode");
    toggle_dev(vcx);
    assert!(has(vcx, "db-config-closed-edit"));
    click(vcx, "db-config-closed-edit");
    wait_for_opens(vcx, &host, 1);
}

#[gpui::test]
fn starter_and_reloaded_notices_render(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    toggle_dev(vcx);
    click(vcx, "db-edit-config");
    wait_for_opens(vcx, &host, 1);
    idle(vcx, &host);
    assert!(host.env.config.is_file(), "the starter was created");
    assert!(has(vcx, "db-notice"));
    let copy = notice_copy(vcx, &host).expect("the starter notice");
    assert!(copy.starts_with("Created a starter config at "), "{copy}");
    // Dismissible; the config line then shows the file.
    host.model.update(vcx, DbmanagerModel::dismiss_notice);
    draw(vcx);
    assert!(!has(vcx, "db-notice"));
    // A config that changed on disk and was reloaded.
    host.model.update(vcx, DbmanagerModel::inject_file_changed);
    idle(vcx, &host);
    assert!(has(vcx, "db-notice"));
    let reloaded = host
        .model
        .read_with(vcx, |m, _| m.config_reloaded_notice())
        .expect("the reloaded notice");
    assert!(reloaded.starts_with(text::CONFIG_RELOADED), "{reloaded}");
}

#[gpui::test]
fn key_ctrl_e_needs_dev_mode(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    focus_root(vcx, &host);
    press(vcx, "ctrl-e");
    idle(vcx, &host);
    assert_eq!(opened_config(&host), 0);
    toggle_dev(vcx);
    focus_root(vcx, &host);
    press(vcx, "ctrl-e");
    wait_for_opens(vcx, &host, 1);
}

#[gpui::test]
fn key_ctrl_f_focuses_search(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    focus_root(vcx, &host);
    press(vcx, "ctrl-f");
    draw(vcx);
    let search = host
        .view
        .read_with(vcx, |v, cx| v.search.read(cx).focus_handle(cx));
    assert!(vcx.update(|window, _| search.is_focused(window)));
}

#[gpui::test]
fn key_escape_dismisses_the_notice(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    toggle_dev(vcx);
    click(vcx, "db-edit-config");
    wait_for_opens(vcx, &host, 1);
    idle(vcx, &host);
    assert!(has(vcx, "db-notice"));
    // While the shortcuts help is open, Escape belongs to it.
    host.model
        .update(vcx, |m, cx| m.set_shortcuts_open(true, cx));
    focus_root(vcx, &host);
    press(vcx, "escape");
    draw(vcx);
    assert!(has(vcx, "db-notice"));
    host.model
        .update(vcx, |m, cx| m.set_shortcuts_open(false, cx));
    press(vcx, "escape");
    draw(vcx);
    assert!(!has(vcx, "db-notice"));
}

#[gpui::test]
fn reload_to_fail_closed_replaces_the_notice_with_the_banner(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    host.model.update(vcx, DbmanagerModel::inject_file_changed);
    idle(vcx, &host);
    assert!(
        host.model
            .read_with(vcx, |m, _| m.config_reloaded_notice())
            .is_some(),
        "the reload notice"
    );
    assert!(!has(vcx, "db-banner-config-closed"));
    // The file is broken, then reloaded: the app fails closed.
    std::fs::write(&host.env.config, "this = [is not a config").expect("a broken config");
    host.model.update(vcx, DbmanagerModel::config_file_changed);
    idle(vcx, &host);
    draw(vcx);
    assert!(snapshot(vcx, &host).config_fail_closed.is_some());
    assert!(has(vcx, "db-banner-config-closed"), "the banner is shown");
    assert!(
        !has(vcx, "db-notice"),
        "the plain reload notice is replaced"
    );
}

#[gpui::test]
fn help_opening_tells_the_model(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    toggle_dev(vcx);
    click(vcx, "db-edit-config");
    wait_for_opens(vcx, &host, 1);
    idle(vcx, &host);
    click(vcx, "db-shortcuts");
    draw(vcx);
    // No getter on the model: the flag shows in `escape`, which leaves the
    // notice alone while the help is open.
    host.model.update(vcx, DbmanagerModel::escape);
    assert!(
        host.model.read_with(vcx, |m, _| m.notice().is_some()),
        "opening the help told the model"
    );
    press(vcx, "escape");
    draw(vcx);
    // The popover took the key: the notice is still there.
    assert!(has(vcx, "db-notice"), "Escape closed the help only");
}

#[gpui::test]
fn escape_on_changed_closed_select_reverts_only(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_with(cx, "member", "Lena Fischer", "", &email_select);
    tall(vcx, &host);
    // A notice the frame would dismiss if the key got past the field: the
    // backup notice of a first save.
    type_into(vcx, "db-edit-name", "Lena F. Fischer");
    click(vcx, "db-save");
    idle(vcx, &host);
    tall(vcx, &host);
    assert!(has(vcx, "db-notice"), "the backup notice");
    click(vcx, "db-edit-email");
    draw(vcx);
    press(vcx, "up");
    press(vcx, "enter");
    draw(vcx);
    assert!(changed(vcx, &host, "email"));
    let (escapes_before, cancels_before) = (escapes(), cancels());
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, "email"), "the field is back");
    assert_eq!(escapes(), escapes_before, "no Escape reached the frame");
    assert_eq!(cancels(), cancels_before, "no Cancel reached the frame");
    assert!(has(vcx, "db-notice"), "and nothing else acted on the key");
}

#[test]
fn help_lists_the_map_without_dev_chord() {
    for dev in [false, true] {
        let rows = shortcuts::rows(dev);
        assert!(
            rows.iter()
                .all(|r| r.keys != vec![vec!["Ctrl", "Alt", "Shift", "D"]]),
            "the developer-mode chord is never listed"
        );
        let has_edit = rows.iter().any(|r| r.keys == vec![vec!["Ctrl", "E"]]);
        assert_eq!(has_edit, dev, "Ctrl+E only in developer mode");
    }
}

#[gpui::test]
fn typing_in_a_field_is_not_a_shortcut(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    click(vcx, "db-edit-title");
    let generation = host
        .model
        .read_with(vcx, |m, _| m.announcement_generation());
    let place_before = place(vcx, &host);
    vcx.simulate_input("nsrfedo");
    vcx.run_until_parked();
    for chord in ["ctrl-a", "ctrl-c", "ctrl-v", "ctrl-z"] {
        press(vcx, chord);
    }
    draw(vcx);
    assert_eq!(place(vcx, &host), place_before);
    assert_eq!(
        host.model
            .read_with(vcx, |m, _| m.announcement_generation()),
        generation,
        "no reload, open or other action ran"
    );
    assert_eq!(picks(&host), 0);
    assert!(host.model.read_with(vcx, |m, _| m.draft().is_some()));
}

#[gpui::test]
fn ctrl_o_behind_a_dialog_does_nothing(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, |m, cx| m.choose_table("author", cx));
    vcx.run_until_parked();
    draw(vcx);
    assert!(has(vcx, "dialog-cancel"), "the leave dialog is open");
    focus_root(vcx, &host);
    let before = place(vcx, &host);
    press(vcx, "ctrl-o");
    idle(vcx, &host);
    assert_eq!(picks(&host), 0, "no picker opened");
    assert_eq!(place(vcx, &host), before);
    assert!(host
        .model
        .read_with(vcx, |m, _| m.leave_request().is_some()));
}

#[gpui::test]
#[expect(clippy::too_many_lines, reason = "one row per shortcut button")]
fn button_tooltips_name_their_keys(cx: &mut TestAppContext) {
    use fm_ui::probe;
    use fm_ui::text::{key_hint, shortcut_tooltip};

    let expect = |tip: Option<&str>, keys| shortcut_tooltip(tip, &key_hint(keys));
    let with_what = |what: &str, keys| expect(Some(what), keys);
    let mut rows: Vec<(&str, String)> = Vec::new();
    let mut check = |vcx: &mut VisualTestContext, tag: &'static str, expected: String| {
        draw(vcx);
        assert_eq!(probe::tooltip(tag), Some(expected.clone()), "{tag}");
        rows.push((tag, expected));
    };

    // The empty state's Open, and the header's.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    check(
        vcx,
        "db-open",
        with_what(text::OPEN_TOOLTIP, text::OPEN_KEYS),
    );
    check(
        vcx,
        "db-reload",
        with_what(text::RELOAD_TOOLTIP, text::RELOAD_KEYS),
    );
    toggle_dev(vcx);
    check(
        vcx,
        "db-edit-config",
        with_what(text::EDIT_CONFIG_TOOLTIP, text::EDIT_CONFIG_KEYS),
    );
    close(vcx, &host);
    check(
        vcx,
        "db-empty-open",
        with_what(text::OPEN_TOOLTIP, text::OPEN_KEYS),
    );
    // The config-failed-closed banner's Edit config (developer mode on).
    let (_closed, vcx) = started(cx, DbmanagerFixture::ConfigFailClosed);
    toggle_dev(vcx);
    check(
        vcx,
        "db-config-closed-edit",
        with_what(text::EDIT_CONFIG_TOOLTIP, text::EDIT_CONFIG_KEYS),
    );
    // A table that allows creating, and the save bar's Save.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    let books = display(vcx, &host, "book");
    check(
        vcx,
        "db-new",
        expect(Some(&text::new_object_tooltip(&books)), text::NEW_KEYS),
    );
    // Clean: the reason sits between the tooltip and the key.
    check(
        vcx,
        "db-save",
        fm_ui::text::button_tooltip(
            Some(text::SAVE_TOOLTIP),
            Some(text::NO_UNSAVED_CHANGES),
            Some(&key_hint(text::SAVE_KEYS)),
        )
        .expect("a tooltip"),
    );
    // Back (history behind) and Forward (none: the reason, then the key).
    let back_to = host
        .model
        .read_with(vcx, |m, _| super::super::workspace::Data::read(m).back_to);
    let with_reason = |reason: &str, keys| {
        fm_ui::text::button_tooltip(None, Some(reason), Some(&key_hint(keys))).expect("a tooltip")
    };
    check(
        vcx,
        "db-back",
        with_what(&text::back_tooltip(&back_to), text::BACK_KEYS),
    );
    check(
        vcx,
        "db-forward",
        with_reason(text::NO_FORWARD, text::FORWARD_KEYS),
    );
    // The same call is Create on a new object.
    click(vcx, "db-new");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(
        probe::tooltip("db-create"),
        Some(with_what(text::CREATE_TOOLTIP, text::SAVE_KEYS))
    );

    // A gone object's Back.
    let (gone, vcx) = with_members(cx, 0);
    click(vcx, "db-list-row-0");
    idle(vcx, &gone);
    gone.env.exec("DELETE FROM loan; DELETE FROM member;");
    gone.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &gone);
    check(
        vcx,
        "db-gone-back",
        with_what(text::GONE_BACK_TOOLTIP, text::BACK_KEYS),
    );
    // Every call site has a row.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tools/dbmanager/view");
    let mut calls = 0;
    for entry in std::fs::read_dir(dir).expect("the view directory") {
        let path = entry.expect("an entry").path();
        if path.extension().is_none_or(|e| e != "rs")
            || path.file_name().is_some_and(|n| n == "tests.rs")
        {
            continue;
        }
        let source: String = std::fs::read_to_string(&path)
            .expect("a view file")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        calls += source.matches(".shortcut(fm_ui::text::key_hint(").count()
            + source.matches(".shortcut(key_hint(").count();
    }
    assert_eq!(
        calls,
        rows.len(),
        "a shortcut button with no row: add it to the table above"
    );
}

#[test]
fn checklist_binds_no_keys_in_render() {
    let source = include_str!("../checklist.rs");
    assert_eq!(
        source.matches("bind_keys").count(),
        1,
        "only `ensure_bindings` binds"
    );
    assert!(source.contains("pub fn ensure_bindings"));
    assert!(!source.contains("impl gpui::Global"), "keys.rs guards once");
    assert!(include_str!("../keys.rs").contains("super::checklist::ensure_bindings(cx)"));
}

/// The focus handle of a view field, for the keyboard walk's checks.
fn nav_focused(cx: &mut VisualTestContext, host: &Host) -> bool {
    focused(cx, host, |v| v.nav_focus.clone())
}

fn list_focused(cx: &mut VisualTestContext, host: &Host) -> bool {
    focused(cx, host, |v| v.list_focus.clone())
}

fn sheet_focused(cx: &mut VisualTestContext, host: &Host) -> bool {
    focused(cx, host, |v| v.sheet_focus.clone())
}

fn tabs(cx: &mut VisualTestContext, n: usize) {
    for _ in 0..n {
        press(cx, "tab");
        draw(cx);
    }
}

/// F6 until the sheet's heading has focus (three regions at most).
fn f6_to_sheet(cx: &mut VisualTestContext, host: &Host) {
    for _ in 0..3 {
        press(cx, "f6");
        draw(cx);
        if sheet_focused(cx, host) {
            return;
        }
    }
    panic!("F6 never reached the sheet");
}

/// Tabs until `target` has focus; fails when it is never reached.
fn tab_to(cx: &mut VisualTestContext, target: &gpui::FocusHandle) {
    for _ in 0..40 {
        if cx.update(|window, _| target.is_focused(window)) {
            return;
        }
        press(cx, "tab");
        draw(cx);
    }
    panic!("Tab never reached the control");
}

#[gpui::test]
#[expect(clippy::too_many_lines, reason = "one walk, written as a single test")]
fn keyboard_only_walk(cx: &mut TestAppContext) {
    // Nothing is open, one database is recent.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    close(vcx, &host);
    assert!(!snapshot(vcx, &host).open);
    // From the window itself: Open, Recent, the help, the empty state's Open,
    // then the recent database.
    focus_root(vcx, &host);
    draw(vcx);
    tabs(vcx, 5);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(snapshot(vcx, &host).open, "the recent database opened");
    resize(vcx, &host, 1366.0, 4000.0);

    // The table list: F6 to it, Down to Books, Enter.
    press(vcx, "f6");
    draw(vcx);
    assert!(nav_focused(vcx, &host), "F6 reaches the table list");
    let tables = host.model.read_with(vcx, |m, _| {
        m.listed_tables()
            .into_iter()
            .map(|t| t.name.clone())
            .collect::<Vec<_>>()
    });
    let book = tables.iter().position(|t| t == "book").expect("Books");
    for _ in 0..book {
        press(vcx, "down");
    }
    press(vcx, "enter");
    idle(vcx, &host);
    assert_eq!(
        place(vcx, &host),
        Place::Table {
            table: "book".into()
        }
    );

    // The object list: F6, Down to The Quiet Harbour, Enter.
    press(vcx, "f6");
    draw(vcx);
    assert!(list_focused(vcx, &host), "F6 reaches the object list");
    let labels = host.model.read_with(vcx, |m, _| {
        m.list_state("book")
            .and_then(|l| l.page.as_ref())
            .map(|p| p.items.iter().map(|i| i.label.clone()).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    let harbour = labels
        .iter()
        .position(|l| l == "The Quiet Harbour")
        .expect("the book");
    for _ in 0..harbour {
        press(vcx, "down");
    }
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(
        matches!(place(vcx, &host), Place::Object { ref label, .. } if label == "The Quiet Harbour")
    );

    // Edit: F6 to the sheet's heading, Tab past Delete… to the title, type,
    // save.
    press(vcx, "f6");
    draw(vcx);
    assert!(sheet_focused(vcx, &host), "F6 reaches the sheet");
    tabs(vcx, 2);
    vcx.simulate_input(" II");
    draw(vcx);
    assert!(host.model.read_with(vcx, |m, _| m.dirty()));
    press(vcx, "ctrl-s");
    idle(vcx, &host);
    draw(vcx);
    assert_eq!(
        stored(vcx, &host, "title"),
        fm_dbmanager::value::DbValue::Text("The Quiet Harbour II".into())
    );

    // Follow the author reference: the next Tab stop after the title.
    tabs(vcx, 1);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(
        matches!(place(vcx, &host), Place::Object { ref table, .. } if table == "author"),
        "{:?}",
        place(vcx, &host)
    );
    press(vcx, "alt-left");
    idle(vcx, &host);
    draw(vcx);
    assert!(matches!(place(vcx, &host), Place::Object { ref table, .. } if table == "book"));

    // A checklist row: Contributors' search, Linked only, the rows' checkboxes
    // and editors, then the linked row's Open.
    let contributions = "m2m:contribution";
    let linked = host.model.read_with(vcx, |m, _| {
        m.m2m(contributions)
            .and_then(|s| s.page.as_ref())
            .and_then(|p| p.items.iter().position(|o| o.linked))
            .expect("a linked row")
    });
    let search = host.view.read_with(vcx, |v, cx| {
        v.checklist
            .search(contributions)
            .expect("the search input")
            .read(cx)
            .focus_handle(cx)
    });
    f6_to_sheet(vcx, &host);
    // Edit links of Contributors opens its editor, with the search focused.
    let edit = host.view.read_with(vcx, |v, _| {
        v.checklist
            .group(contributions)
            .expect("the group's handles")
            .edit
            .clone()
    });
    tab_to(vcx, &edit);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(
        vcx.update(|window, _| search.is_focused(window)),
        "Edit links focuses the search"
    );
    // Linked only, one checkbox per row up to the linked one, its own
    // checkbox, Role, Position, then Open.
    tabs(vcx, 1 + linked + 1 + 2 + 1);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(
        matches!(place(vcx, &host), Place::Object { ref table, .. } if table == "author"),
        "Open on the linked row: {:?}",
        place(vcx, &host)
    );
    press(vcx, "alt-left");
    idle(vcx, &host);
    draw(vcx);

    // Delete and cancel: the sheet's heading, Tab to Delete…, Enter asks, and
    // Enter on the dialog's Cancel keeps the object.
    f6_to_sheet(vcx, &host);
    // Delete… is the first Tab stop after the heading.
    tabs(vcx, 1);
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "dialog-cancel"), "Delete… asked for confirmation");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, "dialog-cancel"), "Cancel closed the dialog");
    assert!(matches!(place(vcx, &host), Place::Object { ref table, .. } if table == "book"));
    assert!(host.model.read_with(vcx, |m, _| m.object().is_some()));
}
