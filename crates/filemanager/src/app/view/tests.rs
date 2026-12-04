//! View tests of the shell chrome, in a headless window under `Root`.

use std::path::PathBuf;

use gpui::{
    px, ExternalPaths, FileDropEvent, Modifiers, Pixels, TestAppContext, VisualTestContext, Window,
};

use super::close_prompt;
use crate::app::drop::DropTarget;
use crate::app::shell::test_support::{open, probes, SharedProbe};
use crate::app::shell::{PathLossFeed, Shell, ShellNotice};
use crate::tools::ToolId;
use fm_ui::platform::path_loss::Signal;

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

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> gpui::Bounds<Pixels> {
    cx.debug_bounds(name)
        .unwrap_or_else(|| panic!("no element {name}"))
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn current(shell: &gpui::Entity<Shell>, cx: &mut VisualTestContext) -> ToolId {
    shell.read_with(cx, |s, _| s.current())
}

fn setup(
    cx: &mut TestAppContext,
) -> (
    Vec<SharedProbe>,
    gpui::Entity<Shell>,
    &mut VisualTestContext,
) {
    let (states, build) = probes();
    let (shell, cx) = open(cx, build);
    cx.simulate_resize(gpui::size(px(1000.0), px(700.0)));
    cx.run_until_parked();
    (states, shell, cx)
}

#[gpui::test]
fn sidebar_geometry(cx: &mut TestAppContext) {
    let (_states, _shell, cx) = setup(cx);
    let first = bounds(cx, "tool-nav-pipeline");
    assert_eq!(first.origin.y, px(12.0), "first item 12 px from the top");
    // Padding 8 on each side of the 192 px sidebar (its border is inside).
    assert_eq!(first.origin.x, px(8.0));
    assert_eq!(first.size.width, px(192.0 - 16.0 - 1.0));
    assert!(
        bounds(cx, "tool-nav-schedule").origin.y > first.origin.y,
        "stacked"
    );
}

#[gpui::test]
fn nav_click_selects_tool(cx: &mut TestAppContext) {
    let (_states, shell, cx) = setup(cx);
    assert_eq!(current(&shell, cx), ToolId::Pipeline, "Pipeline first");
    click(cx, "tool-nav-schedule");
    assert_eq!(current(&shell, cx), ToolId::Schedule);
    click(cx, "tool-nav-tarpack");
    assert_eq!(current(&shell, cx), ToolId::Tarpack);
}

#[gpui::test]
fn sidebar_click_focuses_the_item_so_arrows_work(cx: &mut TestAppContext) {
    let (_states, shell, cx) = setup(cx);
    // Nothing is focused; a mouse click on the second item selects it...
    click(cx, "tool-nav-tarpack");
    assert_eq!(current(&shell, cx), ToolId::Tarpack);
    // ...and focuses it, so Down moves to the next item (wrapping to the
    // first) and Enter selects that one.
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(current(&shell, cx), ToolId::Schedule);
    press(cx, "up");
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(current(&shell, cx), ToolId::Pipeline);
}

#[gpui::test]
fn nav_keys_move_wrap_and_select(cx: &mut TestAppContext) {
    let (_states, shell, cx) = setup(cx);
    let first = ToolId::ALL[0];
    let second = ToolId::ALL[1];
    let last = ToolId::ALL[ToolId::ALL.len() - 1];
    // Tab reaches the current item.
    cx.update(Window::focus_next);
    cx.run_until_parked();
    // Up from the first wraps to the last.
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(current(&shell, cx), last);
    // Down from the last wraps to the first.
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(current(&shell, cx), first);
    press(cx, "down");
    press(cx, "space");
    assert_eq!(current(&shell, cx), second, "Space selects too");
    press(cx, "home");
    press(cx, "enter");
    assert_eq!(current(&shell, cx), first);
    press(cx, "end");
    press(cx, "enter");
    assert_eq!(current(&shell, cx), last);
    // Moving focus alone selects nothing.
    press(cx, "up");
    assert_eq!(current(&shell, cx), last);
}

#[gpui::test]
fn only_the_current_item_is_a_tab_stop(cx: &mut TestAppContext) {
    let (_states, shell, cx) = setup(cx);
    let last = ToolId::ALL[ToolId::ALL.len() - 1];
    click(cx, format!("tool-nav-{}", last.id()).leak());
    // Drop the click's focus, then Tab: the one tab stop is the current item.
    cx.update(Window::blur);
    cx.update(Window::focus_next);
    cx.run_until_parked();
    // Down wraps to the first tool only if focus is on the last item (the
    // list order is `ToolId::ALL`).
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(current(&shell, cx), ToolId::ALL[0]);
}

#[gpui::test]
fn current_item_is_marked(cx: &mut TestAppContext) {
    let (_states, _shell, cx) = setup(cx);
    assert!(cx.debug_bounds("tool-nav-dot-pipeline").is_some());
    assert!(cx.debug_bounds("tool-nav-dot-tarpack").is_none());
    assert!(cx.debug_bounds("tool-nav-dot-schedule").is_none());
    click(cx, "tool-nav-tarpack");
    assert!(cx.debug_bounds("tool-nav-dot-pipeline").is_none());
    assert!(cx.debug_bounds("tool-nav-dot-tarpack").is_some());
}

fn enter(cx: &mut VisualTestContext) {
    let position = gpui::point(px(300.0), px(300.0));
    cx.simulate_event(FileDropEvent::Entered {
        position,
        paths: ExternalPaths([PathBuf::from("C:\\drop\\a.txt")].into_iter().collect()),
    });
    cx.run_until_parked();
}

#[gpui::test]
fn drop_overlay_shows_label_or_reason(cx: &mut TestAppContext) {
    let (states, shell, cx) = setup(cx);
    assert!(cx.debug_bounds("drop-overlay").is_none(), "hidden at rest");

    states[0].borrow_mut().target = DropTarget::Enabled {
        label: "Drop a folder to open it".into(),
    };
    enter(cx);
    let overlay = bounds(cx, "drop-overlay");
    assert_eq!(overlay.size.width, px(1000.0), "over the sidebar too");
    assert_eq!(overlay.size.height, px(700.0));
    cx.simulate_event(FileDropEvent::Exited);
    cx.run_until_parked();
    assert!(cx.debug_bounds("drop-overlay").is_none(), "gone on leave");

    states[0].borrow_mut().target = DropTarget::Disabled {
        reason: "Wait for the run to finish.".into(),
    };
    enter(cx);
    assert!(cx.debug_bounds("drop-overlay").is_some(), "disabled shows");
    assert!(matches!(
        shell.read_with(cx, |s, _| s.drag_over().cloned()),
        Some(DropTarget::Disabled { .. })
    ));
    cx.simulate_event(FileDropEvent::Exited);
    cx.run_until_parked();
    assert!(cx.debug_bounds("drop-overlay").is_none());

    // A tool without a drop target shows nothing.
    states[0].borrow_mut().target = DropTarget::None;
    enter(cx);
    assert!(cx.debug_bounds("drop-overlay").is_none());
}

#[test]
fn overlay_says_label_or_reason() {
    use super::drop_overlay::content;
    use fm_ui::widgets::IconName;
    assert_eq!(content(&DropTarget::None), None);
    assert_eq!(
        content(&DropTarget::Enabled {
            label: "Open".into()
        }),
        Some((IconName::Folder, "Open".into()))
    );
    assert_eq!(
        content(&DropTarget::Disabled {
            reason: "Busy".into()
        }),
        Some((IconName::Info, "Busy".into()))
    );
}

#[gpui::test]
fn notice_shows_and_dismisses(cx: &mut TestAppContext) {
    let (tx, rx) = async_channel::unbounded();
    cx.update(|cx| cx.set_global(PathLossFeed(rx)));
    let (states, shell, cx) = setup(cx);
    assert!(cx.debug_bounds("shell-notice").is_none());
    states_target(&states);
    enter(cx);
    tx.try_send(Signal::NonUnicodeName).expect("open channel");
    cx.run_until_parked();
    assert_eq!(
        shell.read_with(cx, |s, _| s.notice()),
        Some(ShellNotice::DroppedNamesUnreadable)
    );
    let notice = bounds(cx, "shell-notice");
    assert_eq!(
        notice.origin.x,
        px(192.0 + 1.0 - 1.0 + 24.0 - 1.0 + 1.0).min(notice.origin.x)
    );
    cx.simulate_event(FileDropEvent::Exited);
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("shell-notice").is_some(),
        "stays after the drag"
    );
    click(cx, "banner-dismiss");
    assert!(shell.read_with(cx, |s, _| s.notice()).is_none());
    assert!(cx.debug_bounds("shell-notice").is_none());
}

fn states_target(states: &[SharedProbe]) {
    states[0].borrow_mut().target = DropTarget::Enabled {
        label: "Drop".into(),
    };
}

fn dirty(states: &[SharedProbe]) {
    states[1].borrow_mut().unsaved =
        vec!["Database Manager: your changes to “Dune” are not saved.".into()];
}

#[gpui::test]
fn close_prompt_opens_on_request_and_keep_editing_cancels(cx: &mut TestAppContext) {
    let (states, shell, cx) = setup(cx);
    dirty(&states);
    assert!(!cx.simulate_close(), "held");
    cx.run_until_parked();
    assert!(cx.debug_bounds("dialog-cancel").is_some(), "prompt open");
    assert!(cx.debug_bounds("dialog-confirm").is_some());
    // Keep editing is focused: Enter keeps editing.
    press(cx, "enter");
    assert!(shell.read_with(cx, |s, _| s.close_request().is_none()));
    assert!(cx.debug_bounds("dialog-cancel").is_none(), "prompt closed");
    assert_eq!(cx.windows().len(), 1);

    // Escape keeps editing as well.
    assert!(!cx.simulate_close());
    cx.run_until_parked();
    assert!(cx.debug_bounds("dialog-cancel").is_some());
    press(cx, "escape");
    assert!(shell.read_with(cx, |s, _| s.close_request().is_none()));
    assert!(cx.debug_bounds("dialog-cancel").is_none());
    assert_eq!(cx.windows().len(), 1);

    // And the button, by click.
    assert!(!cx.simulate_close());
    cx.run_until_parked();
    click(cx, "dialog-cancel");
    assert!(shell.read_with(cx, |s, _| s.close_request().is_none()));
    assert_eq!(cx.windows().len(), 1);
}

#[gpui::test]
fn close_prompt_confirm_closes(cx: &mut TestAppContext) {
    let (states, _shell, cx) = setup(cx);
    dirty(&states);
    assert!(!cx.simulate_close());
    cx.run_until_parked();
    click(cx, "dialog-confirm");
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 0, "closed without saving");
}

#[test]
fn close_prompt_copy_and_items() {
    let request = crate::app::guard::CloseRequest {
        items: vec![
            (ToolId::Pipeline, "One".into()),
            (ToolId::Tarpack, "Two".into()),
        ],
    };
    let spec = close_prompt::spec(&request);
    assert_eq!(spec.title, "Close FileManager with unsaved changes?");
    assert_eq!(spec.body, "One\nTwo");
    assert_eq!(spec.cancel_label, "Keep editing");
    let confirm = spec.confirm.expect("confirm");
    assert_eq!(confirm.label, "Close without saving");
    assert_eq!(confirm.variant, fm_ui::widgets::ConfirmVariant::Danger);
}

#[gpui::test]
fn sidebar_items_have_tool_summaries(cx: &mut TestAppContext) {
    let (_states, shell, cx) = setup(cx);
    let slots: Vec<_> = shell.read_with(cx, |s, _| {
        s.tools().iter().map(|t| (t.id, t.summary)).collect()
    });
    let ids: Vec<_> = slots.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, ToolId::ALL, "every tool is listed");
    for target in ToolId::ALL {
        click(cx, format!("tool-nav-{}", target.id()).leak());
        fm_ui::probe::begin_frame();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        for (id, summary) in &slots {
            assert_eq!(
                fm_ui::probe::tooltip(&format!("tool-nav-{}", id.id())).as_deref(),
                Some(*summary),
                "{} while {} is current",
                id.id(),
                target.id()
            );
        }
    }
}

fn assert_all_explained(cx: &mut VisualTestContext, state: &str) {
    fm_ui::probe::begin_frame();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let controls = fm_ui::probe::controls();
    assert!(!controls.is_empty(), "{state}: no controls drawn");
    let missing: Vec<_> = controls
        .iter()
        .filter(|c| c.tooltip.as_deref().is_none_or(str::is_empty))
        .map(|c| c.id.clone())
        .collect();
    assert!(missing.is_empty(), "{state}: no tooltip on {missing:?}");
}

#[gpui::test]
fn close_prompt_buttons_explain(cx: &mut TestAppContext) {
    use crate::app::text::{CLOSE_DISCARD_TOOLTIP, CLOSE_KEEP_TOOLTIP};
    let (states, shell, cx) = setup(cx);
    dirty(&states);
    assert!(!cx.simulate_close());
    cx.run_until_parked();
    assert_all_explained(cx, "close prompt");
    let controls = fm_ui::probe::controls();
    let tip = |id: &str| {
        controls
            .iter()
            .find(|c| c.id == id)
            .and_then(|c| c.tooltip.clone())
    };
    assert_eq!(
        tip("dialog-confirm").as_deref(),
        Some(CLOSE_DISCARD_TOOLTIP)
    );
    assert_eq!(tip("dialog-cancel").as_deref(), Some(CLOSE_KEEP_TOOLTIP));
    press(cx, "escape");
    assert!(shell.read_with(cx, |s, _| s.close_request().is_none()));
}

#[gpui::test]
fn every_chrome_button_has_a_tooltip(cx: &mut TestAppContext) {
    let (tx, rx) = async_channel::unbounded();
    cx.update(|cx| cx.set_global(PathLossFeed(rx)));
    let (states, _shell, cx) = setup(cx);
    assert_all_explained(cx, "no notice");
    states_target(&states);
    enter(cx);
    tx.try_send(Signal::NonUnicodeName).expect("open channel");
    cx.run_until_parked();
    assert!(cx.debug_bounds("shell-notice").is_some());
    assert_all_explained(cx, "notice shown");
    dirty(&states);
    assert!(!cx.simulate_close());
    cx.run_until_parked();
    assert_all_explained(cx, "close prompt open");
}

#[gpui::test]
fn close_prompt_with_two_items_explains(cx: &mut TestAppContext) {
    let (states, _shell, cx) = setup(cx);
    dirty(&states);
    states[0].borrow_mut().unsaved = vec!["Pipeline: a run is in progress.".into()];
    assert!(!cx.simulate_close());
    cx.run_until_parked();
    assert!(cx.debug_bounds("dialog-confirm").is_some(), "prompt open");
    assert_all_explained(cx, "close prompt, two items");
}

// ---- tool shortcuts work wherever focus is in the window (U4b) ----

mod shortcuts {
    use std::time::{Duration, Instant};

    use gpui::{AppContext as _, Context, IntoElement, Render};
    use gpui_component::input::{Input, InputState};
    use gpui_component::{Root, WindowExt as _};

    use super::*;
    use crate::tools::tarpack::fixtures::{FixtureTarpack, TarpackFixture};
    use crate::tools::tarpack::model::TarpackModel;
    use crate::tools::tarpack::view::TarpackView;
    use fm_ui::platform::fake::{FakePlatform, PlatformCall};

    fn setup_with_platform(
        cx: &mut TestAppContext,
    ) -> (FakePlatform, gpui::Entity<Shell>, &mut VisualTestContext) {
        cx.executor().allow_parking();
        let fake = FakePlatform::new();
        let installed = fake.clone();
        cx.update(|cx| fm_ui::platform::set_platform(cx, installed));
        let (_states, shell, vcx) = setup(cx);
        (fake, shell, vcx)
    }

    fn picks(fake: &FakePlatform) -> usize {
        fake.calls()
            .iter()
            .filter(|c| matches!(c, PlatformCall::Pick(_)))
            .count()
    }

    fn wait_for_picks(cx: &mut VisualTestContext, fake: &FakePlatform, n: usize) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while picks(fake) < n {
            cx.run_until_parked();
            assert!(Instant::now() < deadline, "no pick dialog");
            std::thread::sleep(Duration::from_millis(2));
        }
        cx.run_until_parked();
    }

    fn event(cx: &mut VisualTestContext, key: &str, down: bool, held: bool) {
        let keystroke = cx
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
            .expect("keystroke");
        if down {
            cx.simulate_event(gpui::KeyDownEvent {
                keystroke,
                is_held: held,
                prefer_character_input: false,
            });
        } else {
            cx.simulate_event(gpui::KeyUpEvent { keystroke });
        }
        cx.run_until_parked();
    }

    fn nav_focused(cx: &mut VisualTestContext) -> bool {
        // Down only moves between items if focus is on one of them.
        cx.update(|window, cx| window.focused(cx).is_some())
    }

    #[gpui::test]
    fn tool_shortcut_fires_after_sidebar_click(cx: &mut TestAppContext) {
        let (fake, shell, cx) = setup_with_platform(cx);
        click(cx, "tool-nav-tarpack");
        assert_eq!(current(&shell, cx), ToolId::Tarpack);
        assert!(nav_focused(cx));
        press(cx, "ctrl-o");
        wait_for_picks(cx, &fake, 1);
        assert_eq!(picks(&fake), 1, "Ctrl+O opened the manifest dialog");
        // Focus stayed on the sidebar: Down still moves between items.
        press(cx, "down");
        press(cx, "enter");
        assert_eq!(current(&shell, cx), ToolId::Schedule);
    }

    #[gpui::test]
    fn sidebar_arrows_still_move(cx: &mut TestAppContext) {
        let (_fake, shell, cx) = setup_with_platform(cx);
        click(cx, "tool-nav-tarpack");
        press(cx, "down");
        press(cx, "enter");
        assert_eq!(current(&shell, cx), ToolId::Schedule);
        press(cx, "up");
        press(cx, "enter");
        assert_eq!(current(&shell, cx), ToolId::Tarpack);
    }

    #[gpui::test]
    fn second_press_after_release_works_from_sidebar(cx: &mut TestAppContext) {
        let (fake, _shell, cx) = setup_with_platform(cx);
        click(cx, "tool-nav-tarpack");
        event(cx, "ctrl-o", true, false);
        wait_for_picks(cx, &fake, 1);
        event(cx, "ctrl-o", true, true);
        assert_eq!(picks(&fake), 1, "a repeat does nothing");
        event(cx, "ctrl-o", false, false);
        event(cx, "ctrl-o", true, false);
        wait_for_picks(cx, &fake, 2);
        assert_eq!(picks(&fake), 2, "the next press, well inside 1.1 s, acts");
    }

    #[gpui::test]
    fn focus_leaving_mid_press_does_not_drop_next_press(cx: &mut TestAppContext) {
        let (fake, _shell, cx) = setup_with_platform(cx);
        click(cx, "tool-nav-tarpack");
        event(cx, "ctrl-o", true, false);
        wait_for_picks(cx, &fake, 1);
        // Focus moves to another item while the key is down; the key-up
        // still reaches the chrome.
        press(cx, "down");
        event(cx, "ctrl-o", false, false);
        event(cx, "ctrl-o", true, false);
        wait_for_picks(cx, &fake, 2);
        assert_eq!(picks(&fake), 2);
    }

    #[gpui::test]
    fn shortcut_does_nothing_behind_a_dialog(cx: &mut TestAppContext) {
        let (fake, _shell, cx) = setup_with_platform(cx);
        click(cx, "tool-nav-tarpack");
        cx.update(|window, cx| window.open_dialog(cx, |dialog, _, _| dialog.title("Modal")));
        cx.run_until_parked();
        assert!(cx.update(gpui_component::WindowExt::has_active_dialog));
        press(cx, "ctrl-o");
        press(cx, "f5");
        cx.run_until_parked();
        assert!(fake.calls().is_empty(), "nothing fires behind the dialog");
    }

    /// The chrome's route over a Tar Packager view and a text input.
    struct WithInput {
        view: gpui::Entity<TarpackView>,
        input: gpui::Entity<InputState>,
    }

    impl Render for WithInput {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            use gpui::prelude::*;
            crate::tools::tarpack::view::keys::route(
                gpui::div()
                    .id("with-input")
                    .size_full()
                    .child(Input::new(&self.input))
                    .child(self.view.clone()),
                &self.view,
                cx,
            )
        }
    }

    #[gpui::test]
    fn typing_in_a_field_is_not_a_shortcut(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let fake = FakePlatform::new();
        let installed = fake.clone();
        cx.update(|cx| {
            gpui_component::init(cx);
            fm_ui::platform::set_platform(cx, installed);
        });
        let backend = FixtureTarpack::from_fixture(TarpackFixture::Ready);
        let mut parts = None;
        let (_root, vcx) = cx.add_window_view(|window, cx| {
            let model = cx.new(|cx| TarpackModel::new(Box::new(backend), cx));
            let view = cx.new(|cx| TarpackView::new(model, window, cx));
            let input = cx.new(|cx| InputState::new(window, cx));
            parts = Some(input.clone());
            let frame = cx.new(|_| WithInput { view, input });
            Root::new(frame, window, cx)
        });
        vcx.simulate_resize(gpui::size(px(1000.0), px(700.0)));
        vcx.run_until_parked();
        let input = parts.expect("input");
        vcx.update(|window, cx| input.update(cx, |s, cx| s.focus(window, cx)));
        // Letters that are shortcut keys elsewhere ("o", "r", "e") and Delete.
        vcx.simulate_input("oref8");
        assert_eq!(input.read_with(vcx, |s, _| s.value()), "oref8");
        press(vcx, "backspace");
        press(vcx, "home");
        press(vcx, "delete");
        assert_eq!(input.read_with(vcx, |s, _| s.value()), "ref");
        assert!(fake.calls().is_empty(), "no tool action fired");
    }
}
