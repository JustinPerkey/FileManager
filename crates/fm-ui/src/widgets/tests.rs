//! View tests of the controls: keyboard behaviour and labels, in a real
//! (headless) window under `Root`, as the app draws them.
//!
//! [`Gallery`] draws one of each widget (also what a screenshot of the set
//! would show); the behaviour tests use [`Probe`], a view of one widget with
//! the state the test reads.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, size, AnyElement, App, Context, Entity, Modifiers, Pixels, Point, SharedString,
    TestAppContext, VisualTestContext, Window,
};
use gpui_component::input::{InputState, TextareaState};
use gpui_component::{h_flex, v_flex, Root, ThemeMode};

use super::middle_path::last_drawn;
use super::*;
use crate::assets::ICON_NAMES;

// MARK: harness

type Builder<S> = Box<dyn Fn(&S, &mut Window, &mut Context<Probe<S>>) -> AnyElement>;

/// A view of whatever `build` draws from `state`.
struct Probe<S: 'static> {
    state: S,
    build: Builder<S>,
}

impl<S: 'static> Render for Probe<S> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A row, so each widget keeps its own width: a click at the centre of
        // its bounds lands on it.
        h_flex()
            .p(px(16.0))
            .items_start()
            .child((self.build)(&self.state, window, cx))
    }
}

/// Opens a window with `build`'s widget in it. Nothing has focus.
fn open<S: 'static>(
    cx: &mut TestAppContext,
    make: impl FnOnce(&mut Window, &mut Context<Probe<S>>) -> S + 'static,
    build: impl Fn(&S, &mut Window, &mut Context<Probe<S>>) -> AnyElement + 'static,
) -> (Entity<Probe<S>>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        crate::theme::apply(ThemeMode::Light, cx);
    });
    let slot: Rc<RefCell<Option<Entity<Probe<S>>>>> = Rc::default();
    let slot_in = slot.clone();
    let (_root, vcx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|cx| Probe {
            state: make(window, cx),
            build: Box::new(build),
        });
        *slot_in.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    vcx.simulate_resize(size(px(800.0), px(600.0)));
    vcx.run_until_parked();
    let view = slot.borrow_mut().take().expect("probe created");
    (view, vcx)
}

/// A key press as a platform delivers it: key down, then key up. Buttons and
/// checkboxes activate from the pair (a lone key down does nothing).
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

/// Focus lands on the first tab stop, as the first Tab press does in a window
/// where nothing is focused.
fn first_tab_stop(cx: &mut VisualTestContext) {
    cx.update(Window::focus_next);
    cx.run_until_parked();
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("no element with debug selector {selector}"))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn counter() -> (
    Rc<Cell<usize>>,
    impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) {
    let count = Rc::new(Cell::new(0));
    let handler = {
        let count = count.clone();
        move |_: &gpui::ClickEvent, _: &mut Window, _: &mut App| count.set(count.get() + 1)
    };
    (count, handler)
}

// MARK: buttons

#[gpui::test]
fn button_click_and_keyboard_activate(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(0));
    let (_view, cx) = open(cx, |_, _| (), {
        let count = count.clone();
        move |(), _, _| {
            let count = count.clone();
            button("run", "Run")
                .debug_selector("run")
                .on_click(move |_, _, _| count.set(count.get() + 1))
                .into_any_element()
        }
    });

    click(cx, "run");
    assert_eq!(count.get(), 1, "a click activates");

    first_tab_stop(cx);
    press(cx, "enter");
    assert_eq!(count.get(), 2, "Tab, then Enter (down and up) activates");

    press(cx, "space");
    assert_eq!(count.get(), 3, "Space (down and up) activates");
}

#[gpui::test]
fn disabled_button_ignores_activation(cx: &mut TestAppContext) {
    let (count, handler) = counter();
    let (_view, cx) = open(cx, |_, _| (), {
        let handler = Rc::new(handler);
        move |(), _, _| {
            let handler = handler.clone();
            button("save", "Save")
                .primary()
                .disabled(true)
                .debug_selector("save")
                .on_click(move |e, w, c| handler(e, w, c))
                .into_any_element()
        }
    });

    click(cx, "save");
    first_tab_stop(cx);
    press(cx, "enter");
    press(cx, "space");
    cx.simulate_keystrokes("tab");
    press(cx, "enter");
    assert_eq!(count.get(), 0, "no click, Enter or Space activates it");
}

#[gpui::test]
fn busy_button_is_inert_and_keeps_label(cx: &mut TestAppContext) {
    let (count, handler) = counter();
    let handler = Rc::new(handler);
    let busy = button("build", "Build").primary().busy(true);
    assert_eq!(busy.visible_label().map(AsRef::as_ref), Some("Build"));
    assert!(busy.is_busy());

    let is_busy = Rc::new(Cell::new(false));
    let (view, cx) = open(cx, |_, _| (), {
        let is_busy = is_busy.clone();
        move |(), _, _| {
            let handler = handler.clone();
            button("build", "Build")
                .primary()
                .busy(is_busy.get())
                .debug_selector("build")
                .on_click(move |e, w, c| handler(e, w, c))
                .into_any_element()
        }
    });
    let focused = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.focused(cx).map(|h| format!("{h:?}")))
    };

    // Idle and focused: Enter works.
    first_tab_stop(cx);
    let before = focused(cx).expect("focused");
    press(cx, "enter");
    assert_eq!(count.get(), 1);

    // Becoming busy while focused keeps the focus; nothing activates it.
    is_busy.set(true);
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(focused(cx), Some(before), "focus stays on the busy button");
    press(cx, "enter");
    press(cx, "space");
    click(cx, "build");
    assert_eq!(count.get(), 1, "a busy button does nothing when activated");
}

#[test]
fn icon_only_button_has_tooltip() {
    // The type is the guarantee: `icon_only` takes the tooltip as an argument,
    // and the label it replaces stays as the accessible name.
    let b = button("dismiss", "Dismiss")
        .quiet()
        .icon_only(IconName::X, "Dismiss");
    assert_eq!(b.visible_label(), None);
    assert_eq!(b.tooltip_text().as_deref(), Some("Dismiss"));
    let with_key = b.shortcut("Esc");
    assert_eq!(
        with_key.tooltip_text().as_deref(),
        Some("Dismiss. Shortcut: Esc")
    );
}

#[test]
fn icon_names_are_the_shipped_icons() {
    let names: Vec<&str> = IconName::ALL.iter().map(|n| n.as_str()).collect();
    assert_eq!(names, ICON_NAMES);
}

#[test]
fn strong_tag_is_text_and_plain_tag_is_muted() {
    let p = crate::theme::Palette::new(ThemeMode::Light);
    assert_eq!(tag("1 edited", None).strong().label_color(&p), p.text);
    assert_eq!(tag("Edited", None).label_color(&p), p.text_muted);
    assert_ne!(p.text, p.text_muted);
}

#[test]
fn tag_weight_is_its_own() {
    assert_eq!(tag("Read-only", None).weight(), gpui::FontWeight::NORMAL);
    assert_eq!(
        tag("1 edited", None).strong().weight(),
        gpui::FontWeight::SEMIBOLD
    );
}

// MARK: checkbox

fn checkbox_probe(cx: &mut TestAppContext) -> (Rc<Cell<CheckState>>, &mut VisualTestContext) {
    let state = Rc::new(Cell::new(CheckState::Unchecked));
    let (_view, cx) = open(cx, |_, _| (), {
        let state = state.clone();
        move |(), _, cx| {
            let this = cx.entity();
            let shared = state.clone();
            div()
                .debug_selector(|| "nullable".into())
                .child(checkbox("nullable", "Nullable", state.get()).on_change(
                    move |next, _, cx| {
                        shared.set(next);
                        this.update(cx, |_, cx| cx.notify());
                    },
                ))
                .into_any_element()
        }
    });
    (state, cx)
}

#[gpui::test]
fn checkbox_cycles_not_set(cx: &mut TestAppContext) {
    let (state, cx) = checkbox_probe(cx);
    // The box is at the left edge of the control.
    let b = bounds(cx, "nullable");
    let on_box = Point::new(b.origin.x + px(8.0), b.center().y);

    for expected in [
        CheckState::Checked,
        CheckState::NotSet,
        CheckState::Unchecked,
    ] {
        cx.simulate_click(on_box, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(state.get(), expected, "click");
    }

    first_tab_stop(cx);
    for expected in [
        CheckState::Checked,
        CheckState::NotSet,
        CheckState::Unchecked,
    ] {
        press(cx, "space");
        assert_eq!(state.get(), expected, "Space");
    }
    assert_eq!(
        CheckState::Unchecked.next().next().next(),
        CheckState::Unchecked
    );
}

#[gpui::test]
fn not_set_shows_the_words(cx: &mut TestAppContext) {
    let (state, cx) = checkbox_probe(cx);
    assert!(
        cx.debug_bounds("not-set").is_none(),
        "unchecked has no extra word"
    );
    first_tab_stop(cx);
    press(cx, "space");
    assert!(
        cx.debug_bounds("not-set").is_none(),
        "checked has no extra word"
    );
    press(cx, "space");
    assert_eq!(state.get(), CheckState::NotSet);
    assert!(
        cx.debug_bounds("not-set").is_some(),
        "not set says so in words"
    );
    press(cx, "space");
    assert!(cx.debug_bounds("not-set").is_none());
}

// MARK: inputs

#[gpui::test]
fn input_typing_and_read_only_selects(cx: &mut TestAppContext) {
    let (view, cx) = open(
        cx,
        |window, cx| {
            let editable = cx.new(|cx| InputState::new(window, cx).placeholder("C:\\jobs"));
            let fixed = cx.new(|cx| {
                let mut s = InputState::new(window, cx);
                s.set_value("read only, still selectable", window, cx);
                s
            });
            (editable, fixed)
        },
        |(editable, fixed), _, _| {
            v_flex()
                .w(px(300.0))
                .gap(px(8.0))
                .child(text_input(editable).mono())
                .child(text_input(fixed).read_only(true))
                .into_any_element()
        },
    );
    let (editable, fixed) = view.read_with(cx, |p, _| p.state.clone());

    cx.update(|window, cx| editable.update(cx, |s, cx| s.focus(window, cx)));
    cx.simulate_input("abc");
    assert_eq!(
        editable.read_with(cx, |s, _| s.value()),
        "abc",
        "typing reaches the state"
    );

    cx.update(|window, cx| fixed.update(cx, |s, cx| s.focus(window, cx)));
    cx.simulate_input("zzz");
    assert_eq!(
        fixed.read_with(cx, |s, _| s.value()),
        "read only, still selectable",
        "a read-only input ignores typing"
    );
    cx.simulate_keystrokes("ctrl-a");
    assert_eq!(
        fixed.read_with(cx, |s, _| s.selected_value()),
        "read only, still selectable",
        "but its text can be selected"
    );
}

#[gpui::test]
fn text_area_takes_lines(cx: &mut TestAppContext) {
    let (view, cx) = open(
        cx,
        |window, cx| cx.new(|cx| TextareaState::new(window, cx)),
        |area, _, _| {
            div()
                .w(px(300.0))
                .child(text_area(area).multiline(4).mono().invalid(true))
                .into_any_element()
        },
    );
    let area = view.read_with(cx, |p, _| p.state.clone());
    cx.update(|window, cx| area.update(cx, |s, cx| s.focus(window, cx)));
    cx.simulate_input("one");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("two");
    assert_eq!(area.read_with(cx, |s, _| s.value()), "one\ntwo");
}

fn prefix_probe(
    cx: &mut TestAppContext,
    with_prefix: bool,
) -> (Entity<InputState>, &mut VisualTestContext) {
    let (view, cx) = open(
        cx,
        |window, cx| {
            cx.new(|cx| {
                let mut s = InputState::new(window, cx);
                s.set_value("text", window, cx);
                s
            })
        },
        move |state, _, _| {
            let field = text_input(state).label("Search");
            let field = if with_prefix {
                field.prefix(
                    div()
                        .debug_selector(|| "prefix".into())
                        .child(icon(IconName::Search)),
                )
            } else {
                field
            };
            div()
                .w(px(300.0))
                .child(div().debug_selector(|| "field".into()).child(field))
                .into_any_element()
        },
    );
    (view.read_with(cx, |p, _| p.state.clone()), cx)
}

#[gpui::test]
fn prefix_draws_inside_field(cx: &mut TestAppContext) {
    let (_, cx) = prefix_probe(cx, true);
    let (field, prefix) = (bounds(cx, "field"), bounds(cx, "prefix"));
    assert!(field.contains(&prefix.origin) && field.contains(&prefix.bottom_right()));
    assert!(
        (prefix.center().y - field.center().y).abs() < px(1.5),
        "vertically centred"
    );
}

#[gpui::test]
fn prefix_click_focuses_field(cx: &mut TestAppContext) {
    let (state, cx) = prefix_probe(cx, true);
    assert!(!cx
        .update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)));
    click(cx, "prefix");
    assert!(cx
        .update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)));
}

fn text_left(state: &Entity<InputState>, cx: &mut VisualTestContext) -> Pixels {
    cx.update(|_, cx| {
        state
            .read(cx)
            .text_bounds()
            .expect("text laid out")
            .origin
            .x
    })
}

#[gpui::test]
fn no_prefix_layout_unchanged(cx: &mut TestAppContext) {
    // Without a prefix the text starts one border (1 px) plus SPACE_2 in from
    // the field's left edge, and the field is as tall as before.
    let (state, cx) = prefix_probe(cx, false);
    let field = bounds(cx, "field");
    assert_eq!(field.size.height, px(32.0));
    let want = field.left() + px(1.0 + crate::theme::tokens::SPACE_2);
    let got = text_left(&state, cx);
    assert!(
        (got - want).abs() < px(0.5),
        "text starts at {got:?}, expected {want:?}"
    );
}

#[gpui::test]
fn prefix_moves_text_right_so_the_measure_detects_a_shift(cx: &mut TestAppContext) {
    let (state, cx) = prefix_probe(cx, true);
    let field = bounds(cx, "field");
    assert!(text_left(&state, cx) > field.left() + px(1.0 + crate::theme::tokens::SPACE_2 + 8.0));
}

#[gpui::test]
fn prefix_click_does_not_focus_disabled_field(cx: &mut TestAppContext) {
    let (view, cx) = open(
        cx,
        |window, cx| cx.new(|cx| InputState::new(window, cx)),
        |state, _, _| {
            div()
                .w(px(300.0))
                .child(
                    text_input(state).disabled(true).prefix(
                        div()
                            .debug_selector(|| "prefix".into())
                            .child(icon(IconName::Search)),
                    ),
                )
                .into_any_element()
        },
    );
    let state = view.read_with(cx, |p, _| p.state.clone());
    click(cx, "prefix");
    assert!(!cx
        .update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)));
}

// MARK: banner and disclosure

#[gpui::test]
fn banner_dismiss_and_action(cx: &mut TestAppContext) {
    let (acted, on_action) = counter();
    let (dismissed, _) = counter();
    let on_action = Rc::new(on_action);
    let (_view, cx) = open(cx, |_, _| (), {
        let dismissed = dismissed.clone();
        move |(), _, _| {
            let on_action = on_action.clone();
            let dismissed = dismissed.clone();
            Banner::new(Tone::Warn, "The manifest changed on disk.")
                .action(
                    button("reload", "Reload")
                        .debug_selector("banner-action")
                        .on_click(move |e, w, c| on_action(e, w, c)),
                )
                .dismiss(move |_, _| dismissed.set(dismissed.get() + 1))
                .into_any_element()
        }
    });
    click(cx, "banner-action");
    assert_eq!((acted.get(), dismissed.get()), (1, 0));
    click(cx, "banner-dismiss");
    assert_eq!((acted.get(), dismissed.get()), (1, 1));

    // Both are reachable and work from the keyboard: Reload, then Dismiss.
    first_tab_stop(cx);
    press(cx, "enter");
    assert_eq!((acted.get(), dismissed.get()), (2, 1), "Reload by Enter");
    cx.simulate_keystrokes("tab");
    press(cx, "enter");
    assert_eq!((acted.get(), dismissed.get()), (2, 2), "Dismiss by Enter");
}

#[gpui::test]
fn banner_path_is_its_own_line(cx: &mut TestAppContext) {
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            v_flex()
                .child(
                    div().debug_selector(|| "with".into()).child(
                        Banner::new(Tone::Info, "Created a starter config.")
                            .path(Some("C:\\x\\dbmanager.toml"))
                            .details("detail")
                            .id("a"),
                    ),
                )
                .child(
                    div()
                        .debug_selector(|| "without".into())
                        .child(Banner::new(Tone::Info, "Plain.").path(None::<&str>).id("b")),
                )
                .into_any_element()
        },
    );
    let banner = bounds(cx, "with");
    let path = bounds(cx, "banner-path");
    assert!(path.top() > banner.top() && path.bottom() <= banner.bottom());
    assert!(path.left() >= banner.left() && path.right() <= banner.right());
    let toggle = bounds(cx, "banner-details-toggle");
    assert!(path.bottom() <= toggle.top(), "path sits above Details");
    assert!(bounds(cx, "without").size.height > px(0.0));
    // Only one path element is drawn: the banner without a path has none.
    assert!(path.bottom() < bounds(cx, "without").top());
}

#[gpui::test]
fn banner_without_path_draws_no_path_element(cx: &mut TestAppContext) {
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            v_flex()
                .child(Banner::new(Tone::Info, "Plain.").id("a"))
                .child(
                    Banner::new(Tone::Info, "Also plain.")
                        .path(None::<&str>)
                        .id("b"),
                )
                .into_any_element()
        },
    );
    assert!(cx.debug_bounds("banner-path").is_none());
}

#[gpui::test]
fn banner_long_path_wraps_inside(cx: &mut TestAppContext) {
    let long = "C:\\folder\\".repeat(30);
    let (_view, cx) = open(
        cx,
        |_, _| (),
        move |(), _, _| {
            div()
                .w(px(800.0))
                .child(div().debug_selector(|| "frame".into()).child(
                    Banner::new(Tone::Info, "Created a starter config.").path(Some(long.clone())),
                ))
                .into_any_element()
        },
    );
    let frame = bounds(cx, "frame");
    let path = bounds(cx, "banner-path");
    assert!(path.left() >= frame.left() && path.right() <= frame.right());
    assert!(path.bottom() <= frame.bottom());
    assert!(path.size.height > px(30.0), "wrapped onto several lines");
}

#[gpui::test]
fn tagged_action_resolves(cx: &mut TestAppContext) {
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            Banner::new(Tone::Info, "Ready.")
                .action(button("tagged", "Go").tag("banner-tagged-action"))
                .into_any_element()
        },
    );
    assert!(
        crate::probe::bounds("banner-tagged-action").is_some(),
        "a tag on a banner action resolves"
    );
    cx.run_until_parked();
}

#[gpui::test]
fn banner_details_toggle(cx: &mut TestAppContext) {
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            Banner::new(Tone::Error, "Could not save.")
                .id("save-error")
                .details("os error 5: access denied")
                .into_any_element()
        },
    );
    assert!(
        cx.debug_bounds("banner-details-text").is_none(),
        "closed at first"
    );
    click(cx, "banner-details-toggle");
    assert!(
        cx.debug_bounds("banner-details-text").is_some(),
        "a click opens it"
    );
    click(cx, "banner-details-toggle");
    assert!(
        cx.debug_bounds("banner-details-text").is_none(),
        "and closes it"
    );
}

#[gpui::test]
fn disclosure_toggles_by_keyboard(cx: &mut TestAppContext) {
    let open_now = Rc::new(Cell::new(false));
    let (_view, cx) = open(cx, |_, _| (), {
        let open_now = open_now.clone();
        move |(), _, cx| {
            let this = cx.entity();
            let shared = open_now.clone();
            Disclosure::new("more", "More")
                .open(open_now.get())
                .on_toggle(move |next, _, cx| {
                    shared.set(next);
                    this.update(cx, |_, cx| cx.notify());
                })
                .child(div().debug_selector(|| "more-body".into()).child("Body"))
                .into_any_element()
        }
    });
    assert!(cx.debug_bounds("more-body").is_none());
    first_tab_stop(cx);
    press(cx, "enter");
    assert!(open_now.get(), "Enter opens");
    assert!(cx.debug_bounds("more-body").is_some(), "the content shows");
    press(cx, "space");
    assert!(!open_now.get(), "Space closes");
    assert!(cx.debug_bounds("more-body").is_none());
}

// MARK: select

fn options() -> Vec<(SharedString, SharedString)> {
    ["Gzip", "Xz", "Zstd"]
        .iter()
        .map(|t| (SharedString::from(*t), SharedString::from(t.to_lowercase())))
        .collect()
}

#[gpui::test]
fn select_opens_and_picks_by_keyboard(cx: &mut TestAppContext) {
    let picked: Rc<RefCell<Vec<SharedString>>> = Rc::default();
    let (_view, cx) = open(cx, |_, _| (), {
        let picked = picked.clone();
        move |(), _, _| {
            let picked = picked.clone();
            select("format", "Archive format", options(), None)
                .width(px(200.0))
                .on_pick(move |value, _, _| picked.borrow_mut().push(value.clone()))
                .into_any_element()
        }
    });
    first_tab_stop(cx);
    let keys = |cx: &mut VisualTestContext, keys: &str| {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
    };

    // Enter opens the list, nothing is chosen yet; Down moves to the first
    // option, then the second; Enter picks it.
    keys(cx, "enter");
    assert!(picked.borrow().is_empty(), "opening picks nothing");
    keys(cx, "down");
    keys(cx, "down");
    keys(cx, "enter");
    assert_eq!(
        *picked.borrow(),
        ["xz"],
        "Down, Down, Enter picks the second"
    );

    // Escape closes an open list without a pick.
    keys(cx, "enter");
    keys(cx, "escape");
    assert_eq!(picked.borrow().len(), 1, "Escape picks nothing");
    // Closed: Enter now opens the list again (an open list would pick).
    keys(cx, "enter");
    assert_eq!(picked.borrow().len(), 1, "Escape closed it");
    keys(cx, "escape");

    // Each of Down, Space and Enter opens a closed select: after it, moving
    // and Enter pick an option. (If the key had not opened the list, the
    // moving key would have, and Enter would have found nothing to pick.)
    for key in ["down", "space", "enter"] {
        let before = picked.borrow().len();
        keys(cx, key);
        keys(cx, "up");
        keys(cx, "enter");
        assert_eq!(
            picked.borrow().len(),
            before + 1,
            "{key} opens, Up moves, Enter picks"
        );
    }
}

// MARK: middle path

#[gpui::test]
fn middle_path_tooltip_is_full_path(cx: &mut TestAppContext) {
    let path =
        r"C:\Deliveries\2026-10\batch-00001\payload\a-rather-long-folder-name\file-00001.bin";
    assert_eq!(
        MiddlePath::new(path).tooltip_text(),
        path,
        "the tooltip is the whole path"
    );

    // Drawn in a narrow box the path stays inside it, however long it is.
    let (_view, cx) = open(
        cx,
        |_, _| (),
        move |(), _, _| {
            div()
                .w(px(260.0))
                .debug_selector(|| "narrow".into())
                .child(MiddlePath::new(path))
                .into_any_element()
        },
    );
    cx.run_until_parked();
    let b = bounds(cx, "narrow");
    assert!(b.size.width <= px(260.0), "{:?}", b.size);
    // The box measured, so the drawn text is the cut path: it has the
    // ellipsis and still ends with the file name.
    let drawn = last_drawn(path);
    assert!(drawn.contains('\u{2026}'), "{drawn}");
    assert!(drawn.ends_with(r"\file-00001.bin"), "{drawn}");
    assert!(drawn.chars().count() < path.chars().count());
}

#[gpui::test]
fn middle_path_with_width_truncates_on_the_first_frame(cx: &mut TestAppContext) {
    let path =
        r"C:\Deliveries\2026-10\batch-00001\payload\a-rather-long-folder-name\file-00001.bin";
    let (_view, cx) = open(
        cx,
        |_, _| (),
        move |(), _, _| {
            div()
                .w(px(600.0))
                .child(MiddlePath::new(path).width(px(200.0)).probe_tag("mp"))
                .into_any_element()
        },
    );
    // `open` parks before returning, so this is the settled text; the first
    // frame cannot be told apart here. It is the same string, because with a
    // width the text is a pure function of it (nothing is measured), and the
    // tarpack view tests draw frames back to back to prove the first frame.
    let drawn = last_drawn(path);
    assert!(drawn.contains('\u{2026}'), "{drawn}");
    assert!(drawn.ends_with(r"\file-00001.bin"), "{drawn}");
    assert_eq!(crate::probe::text("mp").as_deref(), Some(drawn.as_str()));
    // The box (600 px) is wider than the width given, which decides the cut.
    cx.run_until_parked();
    assert_eq!(last_drawn(path), drawn);
}

#[gpui::test]
fn middle_path_with_width_is_stable_across_frames(cx: &mut TestAppContext) {
    let path = r"C:\Deliveries\2026-10\batch-00001\payload\file-00001.bin";
    let (_view, cx) = open(
        cx,
        |_, _| (),
        move |(), _, _| {
            div()
                .w(px(300.0))
                .child(MiddlePath::new(path).width(px(180.0)))
                .into_any_element()
        },
    );
    let first = last_drawn(path);
    for _ in 0..3 {
        cx.simulate_resize(size(px(900.0), px(500.0)));
        cx.run_until_parked();
        cx.simulate_resize(size(px(800.0), px(600.0)));
        cx.run_until_parked();
        assert_eq!(last_drawn(path), first);
    }
}

// MARK: gallery

/// One of each widget, as a screenshot of the set would show.
struct Gallery {
    check: CheckState,
    editable: Entity<InputState>,
    fixed: Entity<InputState>,
    format: Option<SharedString>,
    more: bool,
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let row = || h_flex().gap(px(8.0)).items_center().flex_wrap();
        v_flex()
            .w(px(720.0))
            .p(px(16.0))
            .gap(px(12.0))
            .child(h1("Widgets"))
            .child(h2("Controls"))
            .child(intro("One of each control the tool views are built from."))
            .child(
                row()
                    .child(button("g-secondary", "Secondary"))
                    .child(button("g-primary", "Primary").primary().tag("g-primary"))
                    .child(button("g-quiet", "Quiet").quiet())
                    .child(button("g-danger", "Delete").danger())
                    .child(button("g-icon", "Browse").icon(IconName::Folder))
                    .child(
                        button("g-icon-only", "Copy")
                            .quiet()
                            .icon_only(IconName::Copy, "Copy path"),
                    )
                    .child(button("g-disabled", "Disabled").disabled(true))
                    .child(button("g-busy", "Building").primary().busy(true)),
            )
            .child(
                row()
                    .child(checkbox("g-check", "Nullable", self.check).on_change({
                        let this = this.clone();
                        move |next, _, cx| {
                            this.update(cx, |g, cx| {
                                g.check = next;
                                cx.notify();
                            });
                        }
                    }))
                    .child(
                        select("g-select", "Archive format", options(), self.format.clone())
                            .width(px(160.0))
                            .on_pick({
                                let this = this.clone();
                                move |v, _, cx| {
                                    let v = v.clone();
                                    this.update(cx, |g, cx| {
                                        g.format = Some(v);
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            )
            .child(div().w(px(320.0)).child(text_input(&self.editable).mono()))
            .child(
                div()
                    .w(px(320.0))
                    .child(text_input(&self.fixed).read_only(true)),
            )
            .child(
                Banner::new(Tone::Info, "Three files were added.")
                    .id("g-banner")
                    .action(button("g-banner-action", "Undo"))
                    .dismiss(|_, _| {})
                    .details("added: a.bin, b.bin, c.bin"),
            )
            .child(
                Disclosure::new("g-more", "More options")
                    .open(self.more)
                    .on_toggle({
                        let this = this.clone();
                        move |next, _, cx| {
                            this.update(cx, |g, cx| {
                                g.more = next;
                                cx.notify();
                            });
                        }
                    })
                    .child(small_muted("Nothing else to set.")),
            )
            .child(
                row()
                    .child(tag("tar.zst", Some(IconName::Info)))
                    .child(status(StatusTone::Ok, IconName::CheckCircle, "Ready"))
                    .child(status(StatusTone::Warn, IconName::AlertTriangle, "Missing"))
                    .child(status(StatusTone::Danger, IconName::XCircle, "Failed"))
                    .child(status(StatusTone::Muted, IconName::Circle, "Not run"))
                    .child(step_number(1))
                    .child(chord(&["Ctrl", "O"]))
                    .child(alternatives(&[&["Ctrl", "Enter"], &["F8"]])),
            )
            .child(div().w(px(240.0)).child(MiddlePath::new(
                r"C:\Deliveries\2026-10\batch-00001\payload\file-00001.bin",
            )))
            .child(div().w(px(240.0)).child(skeleton_bar(0.6, false)))
            .child(div().w(px(240.0)).child(skeleton_bar(1.0, true)))
            .child(tabular(body("1,234,567 bytes")))
            .child(muted("Muted body"))
            .child(small("Small"))
            .child(mono("mono-text"))
            .child(mono_small_muted("mono small muted"))
    }
}

fn open_gallery(cx: &mut TestAppContext) -> (Entity<Gallery>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        crate::theme::apply(ThemeMode::Light, cx);
    });
    let slot: Rc<RefCell<Option<Entity<Gallery>>>> = Rc::default();
    let slot_in = slot.clone();
    let (_root, vcx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|cx| Gallery {
            check: CheckState::Unchecked,
            editable: cx.new(|cx| InputState::new(window, cx).placeholder("C:\\jobs")),
            fixed: cx.new(|cx| {
                let mut s = InputState::new(window, cx);
                s.set_value("read only", window, cx);
                s
            }),
            format: None,
            more: false,
        });
        *slot_in.borrow_mut() = Some(view.clone());
        Root::new(view, window, cx)
    });
    vcx.simulate_resize(size(px(800.0), px(900.0)));
    vcx.run_until_parked();
    let view = slot.borrow_mut().take().expect("gallery created");
    (view, vcx)
}

#[gpui::test]
fn gallery_draws_and_every_control_is_a_tab_stop(cx: &mut TestAppContext) {
    let (_view, cx) = open_gallery(cx);

    // The harness resolves a `.tag(..)` once a frame has been drawn.
    crate::probe::begin_frame();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        crate::probe::bounds("g-primary").is_some(),
        "the tagged button resolves"
    );

    // Tab walks every control once and comes back to the start. The stops:
    // secondary, primary, quiet, danger, icon, icon-only, busy (focusable: it
    // is working, not unavailable), checkbox, select, editable input, read-only
    // input (focusable and selectable), banner action, details, dismiss, the
    // disclosure. The disabled button is skipped.
    let mut seen = Vec::new();
    cx.update(Window::focus_next);
    for _ in 0..40 {
        let id = cx.update(|window, cx| window.focused(cx).map(|h| format!("{h:?}")));
        let id = id.expect("something has focus");
        if seen.contains(&id) {
            break;
        }
        seen.push(id);
        cx.simulate_keystrokes("tab");
    }
    assert_eq!(seen.len(), 15, "tab stops: {seen:?}");
}

// MARK: confirmation dialog

const KEY: &str = "test-confirm";

/// What a host view of the dialog records.
#[derive(Clone, Default)]
struct Calls {
    confirmed: Rc<Cell<usize>>,
    cancelled: Rc<Cell<usize>>,
    opener: Rc<Cell<usize>>,
}

fn spec(title: &str) -> ConfirmSpec {
    ConfirmSpec::new(
        title.to_string(),
        "Replace the file?",
        Some(ConfirmButton {
            label: "Replace".into(),
            variant: ConfirmVariant::Danger,
            icon: None,
        }),
    )
}

/// A window with one button (the opener) and the dialog's recorders.
fn confirm_host(cx: &mut TestAppContext) -> (Calls, &mut VisualTestContext) {
    let calls = Calls::default();
    let (_view, cx) = open(cx, |_, _| (), {
        let opener = calls.opener.clone();
        move |(), _, _| {
            let opener = opener.clone();
            button("opener", "Replace…")
                .on_click(move |_, _, _| opener.set(opener.get() + 1))
                .into_any_element()
        }
    });
    (calls, cx)
}

fn sync(cx: &mut VisualTestContext, calls: &Calls, spec: Option<ConfirmSpec>) {
    let (confirmed, cancelled) = (calls.confirmed.clone(), calls.cancelled.clone());
    cx.update(|window, cx| {
        sync_confirm(
            window,
            cx,
            KEY,
            spec,
            move |_, _| confirmed.set(confirmed.get() + 1),
            move |_, _| cancelled.set(cancelled.get() + 1),
        );
    });
    cx.run_until_parked();
}

fn dialog_open(cx: &mut VisualTestContext) -> bool {
    cx.update(<Window as gpui_component::WindowExt>::has_active_dialog)
}

#[gpui::test]
fn confirm_focus_starts_on_cancel_and_escape_cancels(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    sync(cx, &calls, Some(spec("Replace file?")));
    assert!(dialog_open(cx));

    // Focus is on Cancel, not the confirming button: Enter cancels.
    press(cx, "enter");
    assert_eq!((calls.cancelled.get(), calls.confirmed.get()), (1, 0));

    // Escape cancels too. The dialog stays until the model closes it.
    press(cx, "escape");
    assert_eq!(calls.cancelled.get(), 2);
    assert!(dialog_open(cx), "the model closes the dialog, not Escape");

    // The scrim does nothing.
    cx.simulate_click(gpui::point(px(5.0), px(5.0)), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(calls.cancelled.get(), 2);
    assert!(dialog_open(cx));
}

#[gpui::test]
fn confirm_button_confirms(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    sync(cx, &calls, Some(spec("Replace file?")));
    click(cx, "dialog-confirm");
    assert_eq!((calls.confirmed.get(), calls.cancelled.get()), (1, 0));

    // Tab cycles inside the dialog: Cancel -> Replace; Enter confirms.
    cx.simulate_keystrokes("tab");
    press(cx, "enter");
    assert_eq!(calls.confirmed.get(), 2);
    assert_eq!(
        calls.opener.get(),
        0,
        "the opener behind the scrim is unreachable"
    );
}

#[gpui::test]
fn busy_confirm_is_inert(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    let mut busy = spec("Replace file?");
    busy.busy = true;
    sync(cx, &calls, Some(busy));

    press(cx, "escape");
    press(cx, "enter");
    click(cx, "dialog-cancel");
    click(cx, "dialog-confirm");
    assert_eq!((calls.confirmed.get(), calls.cancelled.get()), (0, 0));
    assert!(dialog_open(cx), "the dialog stays while busy");

    // When the work ends, Escape works again.
    sync(cx, &calls, Some(spec("Replace file?")));
    press(cx, "escape");
    assert_eq!(calls.cancelled.get(), 1);
}

#[gpui::test]
fn single_button_form_has_only_cancel(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    let mut single = spec("Done");
    single.confirm = None;
    single.cancel_label = "Close".into();
    sync(cx, &calls, Some(single));
    assert!(cx.debug_bounds("dialog-cancel").is_some());
    assert!(cx.debug_bounds("dialog-confirm").is_none());
    press(cx, "enter");
    assert_eq!(calls.cancelled.get(), 1, "Close is focused first");
}

#[gpui::test]
fn sync_none_closes_and_some_updates_live(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    sync(cx, &calls, Some(spec("Replace file?")));
    let narrow = bounds(cx, "dialog-0").size.width;
    assert_eq!(narrow, px(448.0));

    // A second `Some` updates the open dialog; it does not stack another.
    let mut wide = spec("Replace file?");
    wide.wide = true;
    wide.confirm = None;
    sync(cx, &calls, Some(wide));
    assert_eq!(bounds(cx, "dialog-0").size.width, px(640.0));
    assert!(cx.debug_bounds("dialog-confirm").is_none(), "updated live");
    assert!(cx.debug_bounds("dialog-1").is_none(), "no second dialog");

    sync(cx, &calls, None);
    assert!(!dialog_open(cx));

    // And it can open again.
    sync(cx, &calls, Some(spec("Again")));
    assert!(dialog_open(cx));
}

#[gpui::test]
fn keyboard_opened_dialog_returns_focus_to_opener(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    first_tab_stop(cx);
    sync(cx, &calls, Some(spec("Replace file?")));
    sync(cx, &calls, None);
    assert!(!dialog_open(cx));
    press(cx, "enter");
    assert_eq!(calls.opener.get(), 1, "focus is back on the opener");
}

// MARK: menu button

fn menu_items() -> Vec<MenuItem> {
    ["jobs.toml", "old.toml", "new.toml", "last.toml"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| MenuItem {
            label: name.into(),
            detail: Some("C:\\Deliveries".into()),
            tooltip: None,
            disabled: i == 1,
        })
        .collect()
}

fn menu_host(
    cx: &mut TestAppContext,
    items: fn() -> Vec<MenuItem>,
) -> (Rc<RefCell<Vec<usize>>>, &mut VisualTestContext) {
    menu_host_with(cx, items, None)
}

fn menu_host_with<'a>(
    cx: &'a mut TestAppContext,
    items: fn() -> Vec<MenuItem>,
    shortcut: Option<&'static str>,
) -> (Rc<RefCell<Vec<usize>>>, &'a mut VisualTestContext) {
    let picked: Rc<RefCell<Vec<usize>>> = Rc::default();
    let (_view, cx) = open(cx, |_, _| (), {
        let picked = picked.clone();
        move |(), _, _| {
            let picked = picked.clone();
            // At the right of the window, so the list has room to the left.
            div()
                .w(px(760.0))
                .flex()
                .justify_end()
                .child(
                    MenuButton::new("recent", "Recent")
                        .items(items())
                        .when_some(shortcut, MenuButton::shortcut)
                        .on_select(move |ix, _, _| picked.borrow_mut().push(ix)),
                )
                .into_any_element()
        }
    });
    (picked, cx)
}

fn menu_is_open(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("recent-item-0").is_some()
}

#[gpui::test]
fn menu_opens_with_keys_wraps_and_picks(cx: &mut TestAppContext) {
    let (picked, cx) = menu_host(cx, menu_items);
    first_tab_stop(cx);
    assert!(!menu_is_open(cx));

    // Down opens, on the first row, right-aligned under the trigger.
    press(cx, "down");
    assert!(menu_is_open(cx));
    let list = bounds(cx, "recent-item-0");
    let trigger = bounds(cx, "recent");
    // The rows sit 4 px (the list padding) inside the list's right edge.
    assert!(
        (list.right() + px(4.0) - trigger.right()).abs() <= px(1.0),
        "list right edge {list:?} vs trigger {trigger:?}"
    );
    // Down skips the disabled row, wraps from the last to the first; Up wraps back.
    press(cx, "down");
    press(cx, "down");
    press(cx, "down");
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(*picked.borrow(), vec![3], "0 -> 2 -> 3 -> 0 -> 3");
    assert!(!menu_is_open(cx), "picking closes the list");

    // Enter opens it from the trigger (focus came back); End and Home jump.
    press(cx, "enter");
    assert!(menu_is_open(cx));
    press(cx, "end");
    press(cx, "enter");
    press(cx, "space");
    press(cx, "home");
    press(cx, "space");
    assert_eq!(*picked.borrow(), vec![3, 3, 0]);

    // A click picks too.
    press(cx, "space");
    click(cx, "recent-item-2");
    assert_eq!(*picked.borrow(), vec![3, 3, 0, 2]);
    assert!(!menu_is_open(cx));
}

#[gpui::test]
fn menu_escape_refocuses_trigger(cx: &mut TestAppContext) {
    let (picked, cx) = menu_host(cx, menu_items);
    first_tab_stop(cx);
    for close in ["escape", "tab"] {
        press(cx, "down");
        assert!(menu_is_open(cx), "open before {close}");
        press(cx, close);
        assert!(!menu_is_open(cx), "{close} closes the list");
        // Focus is on the trigger again: Down opens it once more.
        press(cx, "down");
        assert!(menu_is_open(cx), "focus returned after {close}");
        press(cx, "escape");
    }
    assert!(picked.borrow().is_empty());
}

#[gpui::test]
fn empty_menu_is_not_rendered(cx: &mut TestAppContext) {
    let (_picked, cx) = menu_host(cx, Vec::new);
    assert!(cx.debug_bounds("recent").is_none());
    first_tab_stop(cx);
    press(cx, "down");
    assert!(!menu_is_open(cx));
}

#[gpui::test]
fn disabled_item_is_skipped(cx: &mut TestAppContext) {
    let (picked, cx) = menu_host(cx, menu_items);
    first_tab_stop(cx);
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*picked.borrow(), vec![2], "row 1 is disabled: 0 -> 2");

    press(cx, "enter");
    click(cx, "recent-item-1");
    assert!(
        picked.borrow().len() == 1,
        "a click on a disabled row does nothing"
    );
    assert!(menu_is_open(cx), "and the list stays open");
}

// MARK: shortcuts help

fn help_rows() -> Vec<ShortcutRow> {
    vec![
        ShortcutRow {
            keys: vec![vec!["Ctrl", "O"], vec!["F6"]],
            action: "Open a file".into(),
            when: "Always".into(),
        },
        ShortcutRow {
            keys: vec![vec!["Esc"]],
            action: "Dismiss the result".into(),
            when: "When a result is shown".into(),
        },
    ]
}

fn help_host(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<bool>>>, &mut VisualTestContext) {
    let changes: Rc<RefCell<Vec<bool>>> = Rc::default();
    let (_view, cx) = open(cx, |_, _| (), {
        let changes = changes.clone();
        move |(), _, _| {
            let changes = changes.clone();
            div()
                .w(px(760.0))
                .flex()
                .justify_end()
                .child(
                    ShortcutsHelp::new("help", help_rows())
                        .on_open_change(move |open, _, _| changes.borrow_mut().push(open)),
                )
                .into_any_element()
        }
    });
    (changes, cx)
}

#[gpui::test]
fn shortcuts_popover_opens_under_button_and_escape_closes(cx: &mut TestAppContext) {
    let (_changes, cx) = help_host(cx);
    assert!(cx.debug_bounds("help-popover").is_none());
    let button = bounds(cx, "help");

    first_tab_stop(cx);
    press(cx, "enter");
    let popover = bounds(cx, "help-popover");
    assert!(popover.top() >= button.bottom(), "under the button");
    assert!(
        (popover.right() - button.right()).abs() <= px(1.0),
        "right-aligned under the button: {popover:?} vs {button:?}"
    );
    assert!(popover.size.width <= px(576.0), "at most 576 px wide");

    press(cx, "escape");
    assert!(cx.debug_bounds("help-popover").is_none(), "Escape closes");

    // Focus is back on the button: Enter opens it, Escape closes it.
    press(cx, "enter");
    assert!(cx.debug_bounds("help-popover").is_some());
    press(cx, "escape");
    assert!(cx.debug_bounds("help-popover").is_none());
}

#[gpui::test]
fn shortcuts_open_change_fires(cx: &mut TestAppContext) {
    let (changes, cx) = help_host(cx);
    click(cx, "help");
    assert_eq!(*changes.borrow(), vec![true]);
    press(cx, "escape");
    assert_eq!(*changes.borrow(), vec![true, false]);
}

#[gpui::test]
fn enter_elsewhere_in_dialog_does_nothing(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    let mut with_extra = spec("Replace file?");
    with_extra.extra = Some(Rc::new(|_, _| {
        button("extra-button", "Details").into_any_element()
    }));
    sync(cx, &calls, Some(with_extra));

    // Shift+Tab leaves Cancel for the control in the extra region.
    cx.simulate_keystrokes("shift-tab");
    press(cx, "enter");
    assert_eq!((calls.confirmed.get(), calls.cancelled.get()), (0, 0));
    assert!(dialog_open(cx), "Enter outside the buttons keeps it open");

    // Enter on the confirming button does confirm.
    cx.simulate_keystrokes("tab tab");
    press(cx, "enter");
    assert_eq!((calls.confirmed.get(), calls.cancelled.get()), (1, 0));
}

#[gpui::test]
fn shortcuts_columns_align(cx: &mut TestAppContext) {
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            let rows = vec![
            ShortcutRow {
                keys: vec![vec!["Ctrl", "Shift", "Alt", "D"]],
                action: "A long chord".into(),
                when: "Always".into(),
            },
            ShortcutRow {
                keys: vec![vec!["Esc"]],
                action: "Short key with a very long action that has to wrap when the popover reaches its 576 px cap, over and over, many words in a row to force it".into(),
                when: "Result shown".into(),
            },
            ShortcutRow {
                keys: vec![vec!["F6"], vec!["Ctrl", "O"]],
                action: "Alternatives".into(),
                when: "Always".into(),
            },
        ];
            div()
                .w(px(760.0))
                .flex()
                .justify_end()
                .child(ShortcutsHelp::new("help", rows))
                .into_any_element()
        },
    );
    first_tab_stop(cx);
    press(cx, "enter");
    let keys: Vec<_> = (0..3)
        .map(|i| bounds(cx, leak(format!("help-keys-{i}"))))
        .collect();
    let actions: Vec<_> = (0..3)
        .map(|i| bounds(cx, leak(format!("help-action-{i}"))))
        .collect();
    let x = actions[0].left();
    assert!(
        actions.iter().all(|a| (a.left() - x).abs() <= px(0.5)),
        "{actions:?}"
    );
    let widest = keys
        .iter()
        .map(gpui::Bounds::right)
        .fold(px(0.0), Pixels::max);
    assert!(
        x >= widest,
        "actions start past the widest keys cell: {x:?} vs {widest:?}"
    );
    assert!(bounds(cx, "help-popover").size.width <= px(576.0));
}

#[gpui::test]
fn shortcuts_alternatives_wrap_and_never_cover_the_action(cx: &mut TestAppContext) {
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            let rows = vec![
                ShortcutRow {
                    keys: vec![vec!["Up"], vec!["Down"], vec!["Home"], vec!["End"]],
                    action: "Move in the table list, jump to its first or last table, and open the one under the cursor when it is a long sentence".into(),
                    when: "In the table list".into(),
                },
                ShortcutRow {
                    keys: vec![vec!["Ctrl", "Shift", "Alt", "D"]],
                    action: "A long chord".into(),
                    when: "Always".into(),
                },
            ];
            div()
                .w(px(760.0))
                .flex()
                .justify_end()
                .child(ShortcutsHelp::new("help", rows))
                .into_any_element()
        },
    );
    first_tab_stop(cx);
    press(cx, "enter");
    let popover = bounds(cx, "help-popover");
    assert!(popover.size.width <= px(576.0), "at most 576 px wide");
    for i in 0..2 {
        let key = bounds(cx, leak(format!("help-last-key-{i}")));
        let action = bounds(cx, leak(format!("help-action-{i}")));
        assert!(
            key.right() <= action.left(),
            "row {i}: keys end before the action: {key:?} vs {action:?}"
        );
        assert!(
            key.left() >= popover.left() && key.right() <= popover.right(),
            "row {i}: key inside the popover: {key:?} vs {popover:?}"
        );
    }
}

fn many_rows(n: usize) -> Vec<ShortcutRow> {
    (0..n)
        .map(|i| ShortcutRow {
            keys: vec![vec!["Ctrl", "O"]],
            action: format!("Action {i}").into(),
            when: "Always".into(),
        })
        .collect()
}

#[gpui::test]
fn shortcuts_scrollbar_when_it_scrolls(cx: &mut TestAppContext) {
    for (n, bar) in [(40, true), (2, false)] {
        let (_view, cx) = open(
            cx,
            |_, _| (),
            move |(), _, _| {
                div()
                    .w(px(760.0))
                    .flex()
                    .justify_end()
                    .child(ShortcutsHelp::new("help", many_rows(n)))
                    .into_any_element()
            },
        );
        first_tab_stop(cx);
        press(cx, "enter");
        cx.update(|window, cx| _ = window.draw(cx));
        cx.run_until_parked();
        cx.update(|window, cx| _ = window.draw(cx));
        let popover = bounds(cx, "help-popover");
        let rows = bounds(cx, "help-rows");
        assert!(
            rows.bottom() <= popover.bottom(),
            "rows end inside the popover"
        );
        match (bar, cx.debug_bounds("help-scrollbar")) {
            (true, Some(b)) => {
                assert!(b.right() <= popover.right() && b.left() >= popover.left());
                assert!(b.right() > popover.right() - px(40.0), "at the right");
            }
            (false, None) => {}
            (bar, found) => panic!("rows {n}: expected bar {bar}, got {found:?}"),
        }
        press(cx, "escape");
        assert!(cx.debug_bounds("help-popover").is_none());
    }
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

#[gpui::test]
fn confirm_spec_new_defaults_cancel() {
    let s = ConfirmSpec::new("T", "B", None);
    assert_eq!(s.cancel_label.as_ref(), "Cancel");
    assert!(s.extra.is_none() && !s.busy && !s.wide && s.confirm.is_none());
    let s = s.cancel_label("Keep editing");
    assert_eq!(s.cancel_label.as_ref(), "Keep editing");
}

/// The surface's drawn extent (top, bottom), after the entrance has settled
/// (reduced motion) and two draws.
fn surface_span(cx: &mut VisualTestContext) -> (f32, f32) {
    cx.update(|window, cx| {
        cx.set_reduce_motion(true);
        window.draw(cx).clear(cx);
        window.draw(cx).clear(cx);
    });
    let b = bounds(cx, "dialog-0");
    (f32::from(b.origin.y), f32::from(b.origin.y + b.size.height))
}

fn centre_y(cx: &mut VisualTestContext) -> f32 {
    let (top, bottom) = surface_span(cx);
    f32::midpoint(top, bottom)
}

#[gpui::test]
fn dialog_is_centred_vertically(cx: &mut TestAppContext) {
    let (calls, cx) = confirm_host(cx);
    cx.simulate_resize(size(px(1000.0), px(700.0)));
    sync(cx, &calls, Some(spec("Replace file?")));
    let c = centre_y(cx);
    assert!((c - 350.0).abs() <= 1.0, "short body {c}");
    sync(cx, &calls, None);

    let tall: crate::widgets::dialog::ExtraBuilder =
        Rc::new(|_, _| div().h(px(300.0)).into_any_element());
    sync(cx, &calls, Some(spec("Replace file?").extra(tall)));
    assert!((centre_y(cx) - 350.0).abs() <= 1.0, "tall extra");
    sync(cx, &calls, None);

    cx.simulate_resize(size(px(1000.0), px(300.0)));
    let tall: crate::widgets::dialog::ExtraBuilder =
        Rc::new(|_, _| div().h(px(900.0)).into_any_element());
    sync(cx, &calls, Some(spec("Replace file?").extra(tall)));
    let (top, bottom) = surface_span(cx);
    assert!(
        top >= 0.0 && bottom <= 300.0,
        "inside the window: {top} {bottom}"
    );
}

#[gpui::test]
fn disclosure_track_focus_keeps_focus_on_toggle(cx: &mut TestAppContext) {
    let open_now = Rc::new(Cell::new(false));
    let handle: Rc<RefCell<Option<gpui::FocusHandle>>> = Rc::default();
    let (_view, cx) = open(
        cx,
        {
            let handle = handle.clone();
            move |_, cx| *handle.borrow_mut() = Some(cx.focus_handle())
        },
        {
            let open_now = open_now.clone();
            let handle = handle.clone();
            move |(), _, cx| {
                let this = cx.entity();
                let shared = open_now.clone();
                let fh = handle.borrow().clone().expect("handle");
                Disclosure::new("more", "More")
                    .open(open_now.get())
                    .track_focus(&fh)
                    .on_toggle(move |next, _, cx| {
                        shared.set(next);
                        this.update(cx, |_, cx| cx.notify());
                    })
                    .child(div().child("Body"))
                    .into_any_element()
            }
        },
    );
    let fh = handle.borrow().clone().expect("handle");
    first_tab_stop(cx);
    assert!(
        cx.update(|w, _| fh.is_focused(w)),
        "Tab lands on the toggle"
    );
    press(cx, "enter");
    assert!(open_now.get());
    assert!(
        cx.update(|w, _| fh.is_focused(w)),
        "focus stays after Enter"
    );
    press(cx, "space");
    assert!(!open_now.get());
    assert!(
        cx.update(|w, _| fh.is_focused(w)),
        "focus stays after Space"
    );

    // F8: focus the toggle from outside, then Enter toggles it.
    cx.update(gpui::Window::blur);
    assert!(!cx.update(|w, _| fh.is_focused(w)));
    cx.update(|w, cx| fh.focus(w, cx));
    cx.run_until_parked();
    press(cx, "enter");
    assert!(open_now.get(), "Enter toggles after a programmatic focus");
}

// MARK: probe tooltips

/// Starts a frame and draws it, so tags resolve.
fn draw_frame(cx: &mut VisualTestContext) {
    crate::probe::begin_frame();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn tagged_button_records_its_tooltip(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            h_flex()
                .gap(px(8.0))
                .child(button("a", "Save").shortcut("Ctrl+S").tag("a"))
                .child(
                    button("b", "Open")
                        .tooltip("Open a file")
                        .shortcut("Ctrl+O")
                        .tag("b"),
                )
                .child(
                    button("c", "Dismiss")
                        .icon_only(IconName::X, "Dismiss")
                        .tag("c"),
                )
                .child(
                    button("d", "Build")
                        .shortcut("Ctrl+Enter")
                        .disabled(true)
                        .tag("d"),
                )
                .into_any_element()
        },
    );
    draw_frame(cx);
    let built = [
        (
            "a",
            button("a", "Save").shortcut("Ctrl+S"),
            "Shortcut: Ctrl+S",
        ),
        (
            "b",
            button("b", "Open")
                .tooltip("Open a file")
                .shortcut("Ctrl+O"),
            "Open a file. Shortcut: Ctrl+O",
        ),
        (
            "c",
            button("c", "Dismiss").icon_only(IconName::X, "Dismiss"),
            "Dismiss",
        ),
        (
            "d",
            button("d", "Build").shortcut("Ctrl+Enter").disabled(true),
            "Shortcut: Ctrl+Enter",
        ),
    ];
    for (name, twin, literal) in built {
        assert_eq!(twin.tooltip_text().as_deref(), Some(literal), "{name}");
        assert_eq!(
            crate::probe::tooltip(name).as_deref(),
            Some(literal),
            "{name}"
        );
        assert!(crate::probe::bounds(name).is_some(), "{name} bounds");
    }
}

#[gpui::test]
fn button_without_tooltip_or_tag_records_none(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            h_flex()
                .gap(px(8.0))
                .child(button("e", "Go").tag("e"))
                .child(button("f", "Go").shortcut("Ctrl+G"))
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(crate::probe::tooltip("e"), None);
    assert!(crate::probe::bounds("e").is_some());
    assert_eq!(crate::probe::tooltip("f"), None);
}

#[gpui::test]
fn undrawn_button_tooltip_does_not_resolve(cx: &mut TestAppContext) {
    crate::probe::reset();
    let shown = Rc::new(Cell::new(true));
    let (view, cx) = open(
        cx,
        {
            let shown = shown.clone();
            move |_, _| shown
        },
        |shown, _, _| {
            if shown.get() {
                button("g", "Save")
                    .shortcut("Ctrl+S")
                    .tag("g")
                    .into_any_element()
            } else {
                div().into_any_element()
            }
        },
    );
    draw_frame(cx);
    assert_eq!(
        crate::probe::tooltip("g").as_deref(),
        Some("Shortcut: Ctrl+S")
    );
    shown.set(false);
    view.update(cx, |_, cx| cx.notify());
    draw_frame(cx);
    assert_eq!(crate::probe::tooltip("g"), None);
}

#[gpui::test]
fn menu_button_records_its_shortcut_tooltip(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_picked, vcx) = menu_host_with(cx, menu_items, Some("Ctrl+R"));
    draw_frame(vcx);
    assert_eq!(
        crate::probe::tooltip("recent").as_deref(),
        Some("Shortcut: Ctrl+R")
    );
}

#[gpui::test]
fn menu_button_without_shortcut_records_no_tooltip(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_picked, vcx) = menu_host(cx, menu_items);
    draw_frame(vcx);
    assert_eq!(crate::probe::tooltip("recent"), None);
    assert!(crate::probe::bounds("recent").is_some());
}

#[gpui::test]
fn menu_rows_record_their_tooltips(cx: &mut TestAppContext) {
    fn items() -> Vec<MenuItem> {
        let mut items = menu_items();
        items[0].tooltip = Some("C:\\Deliveries\\jobs.toml".into());
        items
    }
    crate::probe::reset();
    let (_picked, cx) = menu_host(cx, items);
    first_tab_stop(cx);
    press(cx, "down");
    draw_frame(cx);
    assert_eq!(
        crate::probe::tooltip("recent-item-0").as_deref(),
        Some("C:\\Deliveries\\jobs.toml")
    );
    assert_eq!(crate::probe::tooltip("recent-item-2"), None);
    assert!(crate::probe::bounds("recent-item-2").is_some());
}

#[gpui::test]
fn menu_button_tooltip_is_recorded_also_when_disabled(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            v_flex()
                .child(
                    MenuButton::new("tip", "Add")
                        .items(menu_items())
                        .tooltip("Pick one"),
                )
                .child(
                    MenuButton::new("tip-off", "Add")
                        .items(menu_items())
                        .tooltip("Not now")
                        .disabled(true),
                )
                .child(
                    MenuButton::new("tip-key", "Add")
                        .items(menu_items())
                        .tooltip("Pick one")
                        .shortcut("Ctrl+R"),
                )
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(crate::probe::tooltip("tip").as_deref(), Some("Pick one"));
    assert_eq!(crate::probe::tooltip("tip-off").as_deref(), Some("Not now"));
    assert_eq!(
        crate::probe::tooltip("tip-key").as_deref(),
        Some("Pick one. Shortcut: Ctrl+R")
    );
}

#[gpui::test]
fn menu_button_track_focus_focuses_the_trigger(cx: &mut TestAppContext) {
    let handle: Rc<RefCell<Option<gpui::FocusHandle>>> = Rc::default();
    let (_view, cx) = open(
        cx,
        {
            let handle = handle.clone();
            move |_, cx| *handle.borrow_mut() = Some(cx.focus_handle())
        },
        {
            let handle = handle.clone();
            move |(), _, _| {
                let fh = handle.borrow().clone().expect("handle");
                MenuButton::new("tracked", "Add")
                    .items(menu_items())
                    .track_focus(&fh)
                    .into_any_element()
            }
        },
    );
    let fh = handle.borrow().clone().expect("handle");
    assert!(!cx.update(|w, _| fh.is_focused(w)));
    cx.update(|w, cx| fh.focus(w, cx));
    cx.run_until_parked();
    assert!(cx.update(|w, _| fh.is_focused(w)));
    // The focused trigger answers the menu's own key.
    press(cx, "down");
    assert!(cx.debug_bounds("tracked-item-0").is_some());
}

#[gpui::test]
fn button_shrink_fits_its_container(cx: &mut TestAppContext) {
    const LONG: &str = "A button label that is much longer than its narrow container";
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            v_flex()
                .child(
                    div()
                        .w(px(120.0))
                        .flex()
                        .child(button("shrunk", LONG).shrink().tooltip(LONG).tag("shrunk")),
                )
                .child(
                    div()
                        .w(px(120.0))
                        .flex()
                        .child(button("plain", LONG).tag("plain")),
                )
                .into_any_element()
        },
    );
    draw_frame(cx);
    let width = |name: &str| crate::probe::bounds(name).expect(name).size.width;
    assert!(width("shrunk") <= px(120.0), "fits: {:?}", width("shrunk"));
    assert!(
        width("plain") > px(120.0),
        "without shrink it is wider: {:?}",
        width("plain")
    );
    assert_eq!(crate::probe::tooltip("shrunk").as_deref(), Some(LONG));
}

// MARK: explanatory tooltips (U17)

#[expect(
    clippy::option_option,
    reason = "absent control vs control without tooltip"
)]
fn control_tooltip(id: &str) -> Option<Option<String>> {
    let found: Vec<_> = crate::probe::controls()
        .into_iter()
        .filter(|c| c.id == id)
        .collect();
    assert!(found.len() <= 1, "{id} is recorded once: {found:?}");
    found.into_iter().next().map(|c| c.tooltip)
}

#[gpui::test]
fn tooltip_composition_with_reason_and_shortcut(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            h_flex()
                .gap(px(8.0))
                .child(
                    button("on", "Open")
                        .tooltip("Choose a file")
                        .shortcut("Ctrl+O")
                        .reason(Some("Wait for the save to finish"))
                        .tag("on"),
                )
                .child(
                    button("off", "Open")
                        .tooltip("Choose a file")
                        .shortcut("Ctrl+O")
                        .disabled(true)
                        .reason(Some("Wait for the save to finish"))
                        .tag("off"),
                )
                .child(
                    button("busy", "Open")
                        .tooltip("Choose a file")
                        .busy(true)
                        .reason(Some("Wait for the save to finish"))
                        .tag("busy"),
                )
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(
        crate::probe::tooltip("on").as_deref(),
        Some("Choose a file. Shortcut: Ctrl+O")
    );
    assert_eq!(
        crate::probe::tooltip("off").as_deref(),
        Some("Choose a file. Wait for the save to finish. Shortcut: Ctrl+O")
    );
    assert_eq!(
        crate::probe::tooltip("busy").as_deref(),
        Some("Choose a file. Wait for the save to finish")
    );
}

/// The quads painted in the popover fill: a shown tooltip adds some.
fn popover_quads(cx: &mut VisualTestContext) -> usize {
    cx.update(|window, cx| {
        use gpui_component::ActiveTheme as _;
        let fill: gpui::Background = cx.theme().tokens.popover.into();
        window
            .painted_quads()
            .iter()
            .filter(|q| q.background == fill)
            .count()
    })
}

fn settle(cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn disabled_button_tooltip_shows_on_hover(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            button("off", "Build")
                .tooltip("Build the archive")
                .disabled(true)
                .reason(Some("Fix the errors first"))
                .debug_selector("off")
                .tag("off")
                .into_any_element()
        },
    );
    settle(cx);
    let before = popover_quads(cx);
    assert_eq!(
        crate::probe::tooltip("off").as_deref(),
        Some("Build the archive. Fix the errors first")
    );
    let at = bounds(cx, "off").center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    settle(cx);
    assert!(
        popover_quads(cx) > before,
        "the tooltip box is painted over the disabled button"
    );
}

#[gpui::test]
fn controls_lists_every_button(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            v_flex()
                .child(button("plain", "Plain").tooltip("Plain tip"))
                .child(button("tagged", "Tagged").shortcut("Ctrl+T").tag("tagged"))
                .child(button("bare", "Bare"))
                .child(
                    Disclosure::new("more", "More")
                        .tooltip_what("the rest")
                        .child(div()),
                )
                .child(
                    Banner::new(Tone::Info, "Hi")
                        .id("note")
                        .details("detail")
                        .dismiss(|_, _| {}),
                )
                .child(ShortcutsHelp::new("help", help_rows()))
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(control_tooltip("plain"), Some(Some("Plain tip".into())));
    assert_eq!(
        control_tooltip("tagged"),
        Some(Some("Shortcut: Ctrl+T".into()))
    );
    assert_eq!(control_tooltip("bare"), Some(None));
    assert_eq!(control_tooltip("more"), Some(Some("Show the rest".into())));
    assert_eq!(
        control_tooltip("help"),
        Some(Some(crate::text::SHORTCUTS_TOOLTIP.into()))
    );
    let dismiss: gpui::ElementId = ("note".into(), "dismiss").into();
    assert_eq!(
        control_tooltip(&dismiss.to_string()),
        Some(Some(crate::text::DISMISS_TOOLTIP.into()))
    );
    let details: gpui::ElementId = ("note".into(), "details-toggle").into();
    assert_eq!(
        control_tooltip(&details.to_string()),
        Some(Some("Show the technical detail".into()))
    );
}

#[gpui::test]
fn controls_lists_popover_triggers_once(cx: &mut TestAppContext) {
    crate::probe::reset();
    let shown = Rc::new(Cell::new(true));
    let (_view, cx) = open(cx, |_, _| (), {
        let shown = shown.clone();
        move |(), _, _| {
            v_flex()
                .child(
                    MenuButton::new("recent", "Recent")
                        .items(menu_items())
                        .tooltip("Reopen a file")
                        .disabled(true)
                        .reason(Some("Nothing to reopen")),
                )
                .when(shown.get(), |col| col.child(button("gone", "Gone")))
                .into_any_element()
        }
    });
    draw_frame(cx);
    assert_eq!(
        control_tooltip("recent"),
        Some(Some("Reopen a file. Nothing to reopen".into()))
    );
    assert!(control_tooltip("gone").is_some());
    shown.set(false);
    cx.update(|window, _| window.refresh());
    draw_frame(cx);
    assert_eq!(
        control_tooltip("gone"),
        None,
        "gone after a redraw without it"
    );
    assert!(control_tooltip("recent").is_some());
}

#[gpui::test]
fn disclosure_tooltip_follows_open(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            h_flex()
                .gap(px(8.0))
                .child(
                    Disclosure::new("closed", "Paths")
                        .tooltip_what("the paths")
                        .child(div()),
                )
                .child(
                    Disclosure::new("open", "Paths")
                        .tooltip_what("the paths")
                        .open(true)
                        .child(div()),
                )
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(
        control_tooltip("closed"),
        Some(Some("Show the paths".into()))
    );
    assert_eq!(control_tooltip("open"), Some(Some("Hide the paths".into())));
}

#[gpui::test]
fn disclosure_tag_records_tooltip(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            Disclosure::new("more", "More")
                .tooltip_what("the rest")
                .tag("more-tag")
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(
        crate::probe::tooltip("more-tag").as_deref(),
        Some("Show the rest")
    );
    assert!(crate::probe::bounds("more-tag").is_some());
}

#[gpui::test]
fn banner_dismiss_and_details_tooltips(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            Banner::new(Tone::Error, "Could not save.")
                .id("b")
                .details("os error 5")
                .dismiss(|_, _| {})
                .into_any_element()
        },
    );
    draw_frame(cx);
    let dismiss: gpui::ElementId = ("b".into(), "dismiss").into();
    assert_eq!(
        control_tooltip(&dismiss.to_string()),
        Some(Some(crate::text::DISMISS_TOOLTIP.into()))
    );
    let details: gpui::ElementId = ("b".into(), "details-toggle").into();
    assert_eq!(
        control_tooltip(&details.to_string()),
        Some(Some("Show the technical detail".into()))
    );
}

#[gpui::test]
fn shortcuts_help_tooltip(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| ShortcutsHelp::new("help", help_rows()).into_any_element(),
    );
    draw_frame(cx);
    assert_eq!(
        crate::probe::tooltip("help").as_deref(),
        Some(crate::text::SHORTCUTS_TOOLTIP)
    );
    assert_eq!(
        control_tooltip("help"),
        Some(Some(crate::text::SHORTCUTS_TOOLTIP.into()))
    );
}

#[gpui::test]
fn dialog_button_tooltips(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (calls, cx) = confirm_host(cx);
    sync(
        cx,
        &calls,
        Some(
            spec("Replace file?")
                .confirm_tooltip("Replace the file")
                .cancel_tooltip("Keep the file"),
        ),
    );
    draw_frame(cx);
    assert_eq!(
        crate::probe::tooltip("dialog-confirm").as_deref(),
        Some("Replace the file")
    );
    assert_eq!(
        crate::probe::tooltip("dialog-cancel").as_deref(),
        Some("Keep the file")
    );
    sync(cx, &calls, Some(spec("Replace file?")));
    draw_frame(cx);
    assert_eq!(
        crate::probe::tooltip("dialog-cancel").as_deref(),
        Some(crate::text::CANCEL_TOOLTIP)
    );
    assert_eq!(crate::probe::tooltip("dialog-confirm"), None);
    assert!(control_tooltip("dialog-cancel").is_some());
    assert!(control_tooltip("dialog-confirm").is_some());
}

/// The size of the help tooltip's text for `text`.
fn help_text_size(cx: &mut TestAppContext, text: &'static str) -> gpui::Size<Pixels> {
    let (_view, cx) = open(
        cx,
        |_, _| (),
        move |(), window, cx| {
            let build = help_tooltip(text.into());
            build(window, cx).into_any_element()
        },
    );
    bounds(cx, "help-tooltip-text").size
}

#[gpui::test]
fn help_tooltip_wraps_long_text(cx: &mut TestAppContext) {
    let short = help_text_size(cx, "A short help text, 30 chars.");
    assert!(short.width < px(HELP_MAX_WIDTH), "{short:?}");
    let long = help_text_size(
        cx,
        "Words that run on and on so that the help text is far wider than the limit and must \
         wrap onto several lines, because a tooltip that is one very long line would run off \
         the window and nobody could read it at all, which is the case this test is about.",
    );
    assert_eq!(long.width, px(HELP_MAX_WIDTH));
    assert!(long.height > short.height * 2.0, "{long:?} vs {short:?}");
}

#[gpui::test]
fn help_tooltip_keeps_line_breaks(cx: &mut TestAppContext) {
    let one = help_text_size(cx, "First line");
    let two = help_text_size(cx, "First line\nSecond line");
    assert!(two.height > one.height * 1.5, "{two:?} vs {one:?}");
    assert!(two.width < px(HELP_MAX_WIDTH));
}

#[gpui::test]
fn focus_tip_flips_and_takes_no_focus(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (count, on_click) = counter();
    let on_click = Rc::new(on_click);
    let top = Rc::new(Cell::new(false));
    let (_view, cx) = open(cx, |_, cx| cx.focus_handle(), {
        let top = top.clone();
        move |handle, _, _| {
            let on_click = on_click.clone();
            let label = div()
                .relative()
                .debug_selector(|| "label".into())
                .child(FocusTip::new("Help for the field").tag("tip"))
                .child("Label");
            v_flex()
                .when(!top.get(), |col| {
                    col.child(
                        button("under", "Under")
                            .track_focus(handle)
                            .debug_selector("under")
                            .on_click(move |e, w, c| on_click(e, w, c)),
                    )
                    .child(div().h(px(8.0)))
                })
                .child(label)
                .into_any_element()
        }
    });
    first_tab_stop(cx);
    let focused = cx.update(|window, cx| window.focused(cx));
    assert!(focused.is_some(), "the button has focus");
    draw_frame(cx);
    let label = bounds(cx, "label");
    let tip = crate::probe::bounds("tip").expect("tip is drawn");
    assert!(
        tip.bottom() <= label.top() + px(1.0),
        "above: {tip:?} {label:?}"
    );
    assert_eq!(tip.left(), label.left());
    assert_eq!(
        cx.update(|window, cx| window.focused(cx)),
        focused,
        "the tip takes no focus"
    );

    // A click on the tip reaches the button under it.
    let under = bounds(cx, "under");
    assert!(tip.intersects(&under), "the tip overlaps the button");
    let at = gpui::point(tip.center().x.min(under.right() - px(1.0)), tip.center().y);
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(count.get(), 1, "the click goes through the tip");

    // At the top of the window there is no room above: it flips below.
    top.set(true);
    cx.update(|window, _| window.refresh());
    draw_frame(cx);
    let label = bounds(cx, "label");
    let tip = crate::probe::bounds("tip").expect("tip is drawn");
    assert!(
        tip.top() >= label.bottom() - px(1.0),
        "below: {tip:?} {label:?}"
    );
}

#[gpui::test]
fn tagged_button_reports_its_label(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| button("l", "Save").tag("l").into_any_element(),
    );
    draw_frame(cx);
    assert_eq!(crate::probe::a11y_label("l").as_deref(), Some("Save"));
}

#[gpui::test]
fn tagged_button_reports_its_accessible_name(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            button("n", "Browse")
                .accessible_name("Browse for gateway.conf")
                .tag("n")
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(
        crate::probe::a11y_label("n").as_deref(),
        Some("Browse for gateway.conf")
    );
}

#[gpui::test]
fn icon_only_button_reports_its_name_not_its_tooltip(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            button("i", "Dismiss result")
                .icon_only(IconName::X, "Close this result")
                .tag("i")
                .into_any_element()
        },
    );
    draw_frame(cx);
    assert_eq!(
        crate::probe::a11y_label("i").as_deref(),
        Some("Dismiss result")
    );
    assert_eq!(
        crate::probe::tooltip("i").as_deref(),
        Some("Close this result")
    );
}

#[gpui::test]
fn button_control_carries_its_accessible_name(cx: &mut TestAppContext) {
    crate::probe::reset();
    let (_view, cx) = open(
        cx,
        |_, _| (),
        |(), _, _| {
            h_flex()
                .child(button("tagged", "Go").accessible_name("Go now").tag("t"))
                .child(
                    button("bare", "Stop")
                        .icon_only(IconName::X, "Halt")
                        .accessible_name("Stop it"),
                )
                .into_any_element()
        },
    );
    draw_frame(cx);
    let controls = crate::probe::controls();
    let name_of = |id: &str| {
        controls
            .iter()
            .find(|c| c.id == id)
            .unwrap_or_else(|| panic!("no control {id}"))
            .accessible_name
            .clone()
    };
    assert_eq!(name_of("tagged").as_deref(), Some("Go now"));
    assert_eq!(name_of("bare").as_deref(), Some("Stop it"));
}
