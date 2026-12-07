//! The reference editor of an editable foreign-key field: the current label
//! (or "Not set"), **Change…** opening the object picker, and **Clear** for a
//! nullable reference that is set.
//!
//! The picker is a non-modal popover under Change…. Its state and queries are
//! the model's (`open_picker`, `picker_search`, `picker_more`, `pick`,
//! `close_picker`); this module draws them and sends the user's input. The
//! popover is controlled by the model: it is open while the model's picker is
//! open for the field. Its keys (Down and Up between the search input and the
//! rows, Enter, Escape) are handled on the panel, not in `keys.rs`.

use std::rc::Rc;

use fm_dbmanager::session::ObjectKey;
use gpui::prelude::*;
use gpui::{
    div, px, transparent_black, Anchor, AnyElement, App, Context, Entity, FocusHandle,
    Focusable as _, FontWeight, KeyDownEvent, Role, ScrollHandle, SharedString, Subscription,
    Window,
};
use gpui_component::dialog::Cancel;
use gpui_component::input::{
    Enter, Escape, IndentInline, InputEvent, InputState, MoveDown, MoveUp, OutdentInline,
};
use gpui_component::popover::Popover;
use gpui_component::{h_flex, v_flex, ThemeStyled as _};

use super::editors::escape_revert;
use super::keys::DismissEscape;
use super::values::{Editor, EditorKind, FieldData, FieldInputs, PickerData};
use super::DbmanagerView;
use crate::tools::dbmanager::model::DbmanagerModel;
use crate::tools::dbmanager::text;
use fm_ui::probe::{record_control, tag_with_text, tag_with_tooltip, Tag as _};
use fm_ui::theme::palette;
use fm_ui::theme::tokens::{FONT_SIZE_MD, RADIUS, REM, SPACE_2};
use fm_ui::widgets::button::tooltip_view;
use fm_ui::widgets::text::{muted, small};
use fm_ui::widgets::{button, icon, skeleton_bar, text_input, IconName};

gpui::actions!(dbmanager_picker, [PickerNext, PickerPrevious]);

/// The panel's key context: Tab and Shift+Tab are bound to [`PickerNext`] and
/// [`PickerPrevious`] in [`ensure_bindings`], deeper than the root's Tab
/// binding, so focus cycles inside the popover.
pub const PICKER_CONTEXT: &str = "DbPicker";

/// The picker's keys; `keys::ensure_bindings` calls this once.
pub fn ensure_bindings(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new("tab", PickerNext, Some(PICKER_CONTEXT)),
        gpui::KeyBinding::new("shift-tab", PickerPrevious, Some(PICKER_CONTEXT)),
    ]);
}

/// What a picker serves: a reference field of the object, or a reference
/// field of one row's link (relation, other object, link field).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub field: String,
    pub link: Option<(String, ObjectKey)>,
}

impl Target {
    /// A reference field of the object.
    #[must_use]
    pub fn field(column: &str) -> Self {
        Self {
            field: column.to_owned(),
            link: None,
        }
    }

    /// A reference link field of `other`'s row in `relation`.
    #[must_use]
    pub fn link(relation: &str, other: &ObjectKey, field: &str) -> Self {
        Self {
            field: field.to_owned(),
            link: Some((relation.to_owned(), other.clone())),
        }
    }

    /// The model's open picker serves this target.
    fn is_open(&self, m: &DbmanagerModel) -> bool {
        m.picker()
            .is_some_and(|p| p.field == self.field && p.link == self.link)
    }

    fn open(&self, m: &mut DbmanagerModel, cx: &mut Context<DbmanagerModel>) {
        match &self.link {
            None => m.open_picker(&self.field, cx),
            Some((relation, other)) => m.open_link_picker(relation, other, &self.field, cx),
        }
    }

    fn clear(&self, m: &mut DbmanagerModel, cx: &mut Context<DbmanagerModel>) {
        match &self.link {
            None => m.clear_reference(&self.field, cx),
            Some((relation, other)) => m.clear_link_reference(relation, other, &self.field, cx),
        }
    }
}

/// The panel's width.
const WIDTH: f32 = 384.0;
/// A result row's height.
const ROW_HEIGHT: f32 = 32.0;
/// Share of the window height at which the panel stops growing.
const MAX_HEIGHT_SHARE: f32 = 0.6;

/// The picker's view state of one reference field: its search input and the
/// focus handles of its result rows.
pub struct PickerUi {
    search: Entity<InputState>,
    rows: Vec<FocusHandle>,
    scroll: ScrollHandle,
    /// The panel's own handle: what "focus is inside the popover" means.
    panel: FocusHandle,
    /// Show more's handle (a Tab stop; tests read it).
    more: FocusHandle,
    _subscription: Subscription,
}

impl PickerUi {
    /// The search input of the picker of `target`; typing searches through
    /// the model.
    pub fn new(target: Target, window: &mut Window, cx: &mut Context<DbmanagerView>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx));
        let subscription = cx.subscribe_in(
            &search,
            window,
            move |this, s, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let typed = s.read(cx).value().to_string();
                    this.model.update(cx, |m, cx| {
                        if target.is_open(m) && m.picker().is_some_and(|p| p.search != typed) {
                            m.picker_search(&typed, cx);
                        }
                    });
                }
            },
        );
        Self {
            search,
            rows: Vec::new(),
            scroll: ScrollHandle::new(),
            panel: cx.focus_handle(),
            more: cx.focus_handle().tab_stop(true),
            _subscription: subscription,
        }
    }

    /// Makes at least `n` row handles.
    pub fn ensure_rows(&mut self, n: usize, cx: &mut Context<DbmanagerView>) {
        while self.rows.len() < n {
            self.rows.push(cx.focus_handle());
        }
    }

    /// Row `n`'s focus handle (tests read it).
    #[cfg(test)]
    #[must_use]
    pub fn row_handle(&self, n: usize) -> Option<FocusHandle> {
        self.rows.get(n).cloned()
    }

    /// Focus is inside the popover: its panel, search input or rows.
    #[must_use]
    pub fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.panel.contains_focused(window, cx)
    }

    /// The panel's focus handle (tests read it).
    #[cfg(test)]
    #[must_use]
    pub fn panel(&self) -> FocusHandle {
        self.panel.clone()
    }

    /// The Show more button's focus handle (tests read it).
    #[cfg(test)]
    #[must_use]
    pub fn more(&self) -> FocusHandle {
        self.more.clone()
    }

    /// The search input's state (tests read it).
    #[cfg(test)]
    #[must_use]
    pub fn search(&self) -> &Entity<InputState> {
        &self.search
    }
}

/// Runs `f` on the model of `entity`'s view.
fn with_model<R>(
    entity: &Entity<DbmanagerView>,
    cx: &mut App,
    f: impl FnOnce(&mut DbmanagerModel, &mut Context<DbmanagerModel>) -> R,
) -> R {
    entity.update(cx, |v, cx| v.model.update(cx, f))
}

/// What the picker's handlers act on.
struct Ctx {
    entity: Entity<DbmanagerView>,
    target: Target,
    trigger: FocusHandle,
    search: Entity<InputState>,
    search_focus: FocusHandle,
    rows: Vec<FocusHandle>,
    keys: Vec<ObjectKey>,
    /// A read is under way: the rows may belong to an older search.
    loading: bool,
    scroll: ScrollHandle,
    panel: FocusHandle,
    more: FocusHandle,
}

impl Ctx {
    /// Closes the picker and returns focus to Change….
    fn close(&self, window: &mut Window, cx: &mut App) {
        let was_open = with_model(&self.entity, cx, |m, cx| {
            let open = self.target.is_open(m);
            if open {
                m.close_picker(cx);
                // Acted on here: focus goes to the trigger now.
                m.take_focus_hint();
            }
            open
        });
        if was_open {
            self.trigger.focus(window, cx);
        }
    }

    /// Picks row `ix`; focus returns to Change….
    fn pick(&self, ix: usize, window: &mut Window, cx: &mut App) {
        let Some(key) = self.keys.get(ix).cloned() else {
            return;
        };
        let was_open = with_model(&self.entity, cx, |m, cx| {
            let open = self.target.is_open(m);
            if open {
                m.pick(key, cx);
                m.take_focus_hint();
            }
            open
        });
        if was_open {
            self.trigger.focus(window, cx);
        }
    }

    /// Tab (or Shift+Tab) moves among the popover's tab stops and wraps at
    /// its ends: focus never leaves the popover by Tab.
    fn tab(&self, back: bool, window: &mut Window, cx: &mut App) {
        let step = |window: &mut Window, cx: &mut App| {
            if back {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        };
        if !self.panel.contains_focused(window, cx) {
            self.search_focus.focus(window, cx);
            return;
        }
        step(window, cx);
        if self.panel.contains_focused(window, cx) {
            return;
        }
        // Past an end: wrap. Forward lands on the search input; backward
        // walks forward from it to the last stop inside.
        self.search_focus.focus(window, cx);
        if back {
            let mut last = self.search_focus.clone();
            for _ in 0..8 {
                window.focus_next(cx);
                match window.focused(cx) {
                    Some(h) if self.panel.contains_focused(window, cx) && h != last => last = h,
                    _ => break,
                }
            }
            last.focus(window, cx);
        }
    }

    /// The row that has focus.
    fn focused_row(&self, window: &Window) -> Option<usize> {
        self.rows
            .iter()
            .take(self.keys.len())
            .position(|h| h.is_focused(window))
    }

    fn focus_row(&self, ix: usize, window: &mut Window, cx: &mut App) {
        if let Some(h) = self.rows.get(ix) {
            self.scroll.scroll_to_item(ix);
            h.focus(window, cx);
        }
    }

    /// Down, Up and Enter while a row has focus, and Down from the search
    /// input. Returns whether the key was used.
    fn key(&self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        let row = self.focused_row(window);
        let in_search = self.search_focus.is_focused(window);
        match key {
            "down" if in_search && !self.keys.is_empty() => self.focus_row(0, window, cx),
            "down" | "up" if in_search => {}
            "down" => match row {
                Some(i) if i + 1 < self.keys.len() => self.focus_row(i + 1, window, cx),
                Some(_) => {}
                None => return false,
            },
            "up" => match row {
                Some(0) => self.search_focus.focus(window, cx),
                Some(i) => self.focus_row(i - 1, window, cx),
                None => return false,
            },
            "enter" => match row {
                Some(i) => self.pick(i, window, cx),
                None if in_search && !self.loading && !self.keys.is_empty() => {
                    self.pick(0, window, cx);
                }
                None => return false,
            },
            _ => return false,
        }
        true
    }
}

/// What a reference control draws: Change… (or Choose…), the popover and
/// Clear, beside `shown`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts the control draws"
)]
pub struct Spec<'a> {
    pub target: Target,
    /// The tag and selector of Change…; Clear's is `<name>-clear`.
    pub name: String,
    /// The tooltip of Clear ("Clear <field>").
    pub clear_tip: String,
    pub trigger: &'a FocusHandle,
    pub ui: &'a PickerUi,
    pub choose: bool,
    pub clearable: bool,
    pub read_only: bool,
    pub tooltip: String,
    pub picker: Option<PickerData>,
    /// The control takes the whole width of its container (an object's
    /// field); else it is as wide as its parts (a link field).
    pub wide: bool,
}

/// The reference editor: `shown` (the label or "Not set") with Change… and
/// Clear beside it.
pub fn reference_editor(
    entity: &gpui::Entity<DbmanagerView>,
    f: &FieldData,
    e: &Editor,
    inputs: &FieldInputs,
    shown: AnyElement,
    cx: &App,
) -> AnyElement {
    let EditorKind::Reference {
        clearable,
        choose,
        tooltip,
        ..
    } = &e.kind
    else {
        return shown;
    };
    let (Some(trigger), Some(ui)) = (inputs.trigger(&f.column), inputs.picker(&f.column)) else {
        return shown;
    };
    let spec = Spec {
        target: Target::field(&f.column),
        name: format!("db-change-{}", f.column),
        clear_tip: text::clear_field(&f.display_name),
        trigger,
        ui,
        choose: *choose,
        clearable: *clearable,
        read_only: e.read_only,
        tooltip: tooltip.clone(),
        picker: e.picker.clone(),
        wide: true,
    };
    let clear_name = format!("db-clear-{}", f.column);
    let control = reference_control(entity, &spec, &clear_name, shown, cx);
    // Escape on Change… or Clear, popover closed, puts a changed field back.
    // An open popover's Escape and Cancel are captured by its panel, which
    // stops them, so they never get here: the first Escape only closes it.
    // Both actions are caught: Escape is bound to the frame's dismiss action,
    // and to Cancel in the popover's context.
    let (on_escape, on_cancel) = (
        (entity.clone(), f.column.clone(), trigger.clone()),
        (entity.clone(), f.column.clone(), trigger.clone()),
    );
    div()
        .w_full()
        .on_action(move |_: &DismissEscape, window, cx| {
            revert_on_escape(&on_escape, window, cx);
        })
        .on_action(move |_: &Cancel, window, cx| {
            revert_on_escape(&on_cancel, window, cx);
        })
        .child(control)
        .into_any_element()
}

/// Escape in a changed reference: reverts it and focuses Change…, and stops
/// the key (also while a save runs, when the model refuses the revert). An
/// unchanged field lets the key go on.
fn revert_on_escape(
    (entity, column, trigger): &(Entity<DbmanagerView>, String, FocusHandle),
    window: &mut Window,
    cx: &mut App,
) {
    if escape_revert(entity, column, cx) {
        trigger.focus(window, cx);
    } else {
        cx.propagate();
    }
}

/// The control itself: `shown`, Change… with its popover, and Clear.
pub fn reference_control(
    entity: &gpui::Entity<DbmanagerView>,
    spec: &Spec<'_>,
    clear_name: &str,
    shown: AnyElement,
    cx: &App,
) -> AnyElement {
    let (trigger, ui) = (spec.trigger, spec.ui);
    let name = spec.name.clone();
    let label = if spec.choose {
        text::CHOOSE
    } else {
        text::CHANGE
    };
    let change = button(SharedString::from(name.clone()), label)
        .tooltip(spec.tooltip.clone())
        .reason(spec.read_only.then_some(text::REASON_SAVING))
        .disabled(spec.read_only)
        .track_focus(trigger);
    let tip = change.tooltip_text();
    let ctx = Rc::new(Ctx {
        entity: entity.clone(),
        target: spec.target.clone(),
        trigger: trigger.clone(),
        search: ui.search.clone(),
        search_focus: ui.search.read(cx).focus_handle(cx),
        rows: ui.rows.clone(),
        keys: spec
            .picker
            .iter()
            .flat_map(|p| p.rows.iter().map(|r| r.key.clone()))
            .collect(),
        loading: spec.picker.as_ref().is_some_and(|p| p.loading),
        scroll: ui.scroll.clone(),
        panel: ui.panel.clone(),
        more: ui.more.clone(),
    });
    let data = Rc::new(spec.picker.clone());
    let popover = Popover::new(SharedString::from(format!("{name}-popover")))
        .appearance(false)
        .anchor(Anchor::TopLeft)
        .open(spec.picker.is_some())
        .track_focus(&ctx.search_focus)
        .trigger(change.into_button(cx))
        .on_open_change({
            let ctx = ctx.clone();
            move |open, window, cx| {
                if *open {
                    let target = ctx.target.clone();
                    with_model(&ctx.entity, cx, |m, cx| target.open(m, cx));
                    // A fresh search each time it opens.
                    ctx.search
                        .update(cx, |s, cx| s.set_value(String::new(), window, cx));
                } else {
                    ctx.close(window, cx);
                }
            }
        })
        .content({
            let ctx = ctx.clone();
            move |_, window, cx| match &*data {
                Some(d) => panel(&ctx, d, window, cx),
                None => div().into_any_element(),
            }
        });
    // The popover's trigger cannot take a wrapper, so the element around it
    // records Change… for `probe::controls`.
    let change = tag_with_text(
        tag_with_tooltip(
            record_control(
                div().child(popover).debug_selector({
                    let name = name.clone();
                    move || name.clone()
                }),
                name.clone(),
                tip.clone(),
            ),
            name.clone(),
            tip,
        ),
        format!("{name}-choice"),
        label,
    );
    let clear = spec.clearable.then(|| clear_button(&ctx, spec, clear_name));
    h_flex()
        .when(spec.wide, Styled::w_full)
        .gap(px(SPACE_2))
        .items_center()
        .child(div().when(spec.wide, |d| d.flex_1().min_w_0()).child(shown))
        .child(change)
        .children(clear)
        .into_any_element()
}

/// **Clear** for a nullable reference that is set.
fn clear_button(ctx: &Rc<Ctx>, spec: &Spec<'_>, name: &str) -> AnyElement {
    let (ctx, name) = (ctx.clone(), name.to_owned());
    let button = button(SharedString::from(name.clone()), text::CLEAR)
        .quiet()
        .tooltip(spec.clear_tip.clone())
        .reason(spec.read_only.then_some(text::REASON_SAVING))
        .disabled(spec.read_only)
        .on_click(move |_, window, cx| {
            let target = ctx.target.clone();
            with_model(&ctx.entity, cx, |m, cx| target.clear(m, cx));
            // The button goes: focus rests on Change….
            ctx.trigger.focus(window, cx);
        });
    let tip = button.tooltip_text();
    tag_with_tooltip(
        div().child(button).debug_selector({
            let name = name.clone();
            move || name.clone()
        }),
        name,
        tip,
    )
    .into_any_element()
}

/// The open picker: the search input and the results.
#[expect(clippy::too_many_lines, reason = "one panel: rows, states, keys")]
fn panel(ctx: &Rc<Ctx>, d: &PickerData, window: &mut Window, cx: &App) -> AnyElement {
    let p = *palette(cx);
    let max_height = window.viewport_size().height * MAX_HEIGHT_SHARE;
    let rows = d.rows.iter().enumerate().map(|(ix, r)| {
        let handle = ctx.rows[ix].clone();
        let ring = handle.is_focused(window);
        let on_click = ctx.clone();
        let name = format!("db-picker-row-{ix}");
        h_flex()
            .id(SharedString::from(name.clone()))
            .track_focus(&handle)
            .role(Role::ListBoxOption)
            .aria_label(r.label.clone())
            .w_full()
            .flex_none()
            .h(px(ROW_HEIGHT))
            .px(px(SPACE_2))
            .gap(px(SPACE_2))
            .items_center()
            .rounded(px(RADIUS))
            .border_1()
            .border_color(if ring {
                p.focus_ring
            } else {
                transparent_black()
            })
            .text_size(px(FONT_SIZE_MD * REM))
            .cursor_pointer()
            .when(ring, |d| d.bg(p.surface_sunken))
            .when(r.current, |d| d.font_weight(FontWeight::SEMIBOLD))
            .hover(|d| d.bg(p.surface_sunken))
            .tooltip(tooltip_view(r.label.clone().into()))
            .child(div().flex_1().min_w_0().truncate().child(r.label.clone()))
            .child(
                div()
                    .flex_none()
                    .w(px(16.0))
                    .when(r.current, |d| d.child(icon(IconName::Check))),
            )
            .on_click(move |_, window, cx| on_click.pick(ix, window, cx))
            .debug_selector({
                let name = name.clone();
                move || name.clone()
            })
            .tag(name)
    });
    let list = (!d.rows.is_empty()).then(|| {
        v_flex()
            .id("db-picker-list")
            .role(Role::ListBox)
            .aria_label(d.placeholder.clone())
            .track_scroll(&ctx.scroll)
            .min_h_0()
            .overflow_y_scroll()
            .children(rows)
    });
    let skeleton = (d.loading && d.rows.is_empty()).then(|| {
        v_flex()
            .id("db-picker-loading")
            .role(Role::Status)
            .aria_label(text::LOADING_MORE)
            .debug_selector(|| "db-picker-loading".to_string())
            .w_full()
            .gap(px(SPACE_2))
            .p(px(SPACE_2))
            .child(skeleton_bar(0.6, false))
            .child(skeleton_bar(0.4, false))
            .child(muted(text::LOADING_MORE))
    });
    let empty = d.empty.clone().map(|line| {
        div()
            .p(px(SPACE_2))
            .child(muted(line))
            .debug_selector(|| "db-picker-empty".to_string())
    });
    let error = d.error.clone().map(|line| {
        let retry = ctx.clone();
        let more = !d.rows.is_empty();
        v_flex()
            .gap(px(SPACE_2))
            .p(px(SPACE_2))
            .child(small(line))
            .child(
                div()
                    .child(
                        button("db-picker-retry", text::TRY_AGAIN)
                            .tooltip(text::PICKER_RETRY_TOOLTIP)
                            .on_click(move |_, _, cx| {
                                with_model(&retry.entity, cx, |m, cx| {
                                    if more {
                                        m.picker_more(cx);
                                    } else {
                                        let search = m
                                            .picker()
                                            .map(|p| p.search.clone())
                                            .unwrap_or_default();
                                        m.picker_search(&search, cx);
                                    }
                                });
                            })
                            .tag("db-picker-retry"),
                    )
                    .debug_selector(|| "db-picker-retry".to_string()),
            )
            .debug_selector(|| "db-picker-error".to_string())
    });
    let more = d.more.then(|| {
        let more = ctx.clone();
        div()
            .p(px(SPACE_2))
            .child(
                button("db-picker-more", text::SHOW_MORE)
                    .quiet()
                    .tooltip(text::PICKER_MORE_TOOLTIP)
                    .busy(d.loading)
                    .track_focus(&more.more)
                    .on_click(move |_, _, cx| {
                        with_model(&more.entity, cx, DbmanagerModel::picker_more);
                    })
                    .debug_selector("db-picker-more")
                    .tag("db-picker-more"),
            )
            .debug_selector(|| "db-picker-more-slot".to_string())
    });
    let (down, up, enter, escape, cancel, keys, tabs) = (
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
        ctx.clone(),
    );
    v_flex()
        .popover_style(cx)
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
        .rounded(px(RADIUS))
        .p(px(SPACE_2))
        .gap(px(SPACE_2))
        .w(px(WIDTH))
        .max_h(max_height)
        .id("db-picker")
        .track_focus(&ctx.panel)
        .key_context(PICKER_CONTEXT)
        // A press on the panel itself (its padding, the empty text) would
        // leave focus on this handle, which draws nothing: it goes to the
        // search input. A child that takes focus keeps it.
        .on_mouse_down(gpui::MouseButton::Left, {
            let ctx = ctx.clone();
            move |_, window, cx| {
                let ctx = ctx.clone();
                window.defer(cx, move |window, cx| {
                    if ctx.panel.is_focused(window) {
                        ctx.search_focus.focus(window, cx);
                    }
                });
            }
        })
        .capture_action({
            let tabs = tabs.clone();
            move |_: &PickerNext, window, cx| {
                tabs.tab(false, window, cx);
                cx.stop_propagation();
            }
        })
        .capture_action({
            let tabs = tabs.clone();
            move |_: &PickerPrevious, window, cx| {
                tabs.tab(true, window, cx);
                cx.stop_propagation();
            }
        })
        .capture_action({
            let tabs = tabs.clone();
            move |_: &IndentInline, window, cx| {
                tabs.tab(false, window, cx);
                cx.stop_propagation();
            }
        })
        .capture_action({
            let tabs = tabs.clone();
            move |_: &OutdentInline, window, cx| {
                tabs.tab(true, window, cx);
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &MoveDown, window, cx| {
            if down.key("down", window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &MoveUp, window, cx| {
            if up.key("up", window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &Enter, window, cx| {
            if enter.key("enter", window, cx) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &Escape, window, cx| {
            escape.close(window, cx);
            cx.stop_propagation();
        })
        .capture_action(move |_: &Cancel, window, cx| {
            cancel.close(window, cx);
            cx.stop_propagation();
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            if keys.key(event.keystroke.key.as_str(), window, cx) {
                window.prevent_default();
                cx.stop_propagation();
            }
        })
        .child(
            div()
                .child(
                    text_input(&ctx.search)
                        .label(d.placeholder.clone())
                        .prefix(div().child(icon(IconName::Search))),
                )
                .debug_selector(|| "db-picker-search".to_string())
                .tag("db-picker-search"),
        )
        .children(list)
        .children(skeleton)
        .children(error)
        .children(empty)
        .children(more)
        // A marker for the harness, drawn only while no read is waiting. It
        // is out of the layout (absolute, empty), so it adds no gap.
        .children((!d.loading).then(|| {
            div()
                .absolute()
                .size_0()
                .debug_selector(|| "db-picker-settled".to_string())
                .tag("db-picker-settled")
        }))
        .debug_selector(|| "db-picker".to_string())
        .tag("db-picker")
        .into_any_element()
}
