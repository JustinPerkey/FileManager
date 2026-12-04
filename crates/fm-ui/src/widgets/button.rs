//! The button over gpui-component's `Button`.
//!
//! gpui-component supplies focus, Tab order, Enter and Space activation, the
//! focus ring and the tooltip; this module supplies the look. The variant is
//! gpui-component's `Custom` one so the hover and pressed fills are ours, and
//! the rest-state fill, border and text colour are set on the element, which
//! gpui-component replays inside its own hover and disabled states.
//!
//! A tagged button (`FmButton::tag`) records its tooltip for
//! `fm_ui::probe::tooltip`.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, AnyView, App, ClickEvent, ElementId, FocusHandle, Hsla, SharedString, Window};
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_component::spinner::Spinner;
use gpui_component::tooltip::Tooltip;
use gpui_component::{h_flex, Disableable as _, Sizable as _, Size};

use super::icon::{icon, IconName};
use crate::theme::tokens::{FONT_SIZE_MD, RADIUS, REM, SPACE_1, SPACE_3};
use crate::theme::{palette, Palette, DISABLED_OPACITY, QUIET_DISABLED_OPACITY};

/// Height of a button: padding 4 + a 1.4 line of 14 px + the 1 px borders.
const HEIGHT: f32 = 30.0;
/// The smallest a button gets (an icon-only one).
const MIN_SIZE: f32 = 24.0;

/// How a button is dressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Variant {
    /// `surface` fill, `border` outline.
    #[default]
    Secondary,
    /// The one accent-filled action of a view.
    Primary,
    /// Transparent until hovered.
    Quiet,
    /// `danger` label and outline on `surface`; never filled.
    Danger,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A button. Build it with [`button`].
#[derive(IntoElement)]
#[expect(clippy::struct_excessive_bools, reason = "independent builder flags")]
pub struct FmButton {
    id: ElementId,
    label: SharedString,
    label_visible: bool,
    variant: Variant,
    icon: Option<IconName>,
    icon_flip: bool,
    flip_trailing: bool,
    trailing: Option<IconName>,
    disabled: bool,
    busy: bool,
    tooltip: Option<SharedString>,
    shortcut: Option<SharedString>,
    reason: Option<SharedString>,
    on_click: Option<ClickHandler>,
    focus: Option<FocusHandle>,
    debug_selector: Option<SharedString>,
    accessible_name: Option<SharedString>,
    tab_stop: bool,
    shrink: bool,
}

/// A secondary button. `label` is the visible text, and the accessible name
/// when [`FmButton::icon_only`] hides it.
#[must_use]
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> FmButton {
    FmButton {
        id: id.into(),
        label: label.into(),
        label_visible: true,
        variant: Variant::Secondary,
        icon: None,
        icon_flip: false,
        flip_trailing: false,
        trailing: None,
        disabled: false,
        busy: false,
        tooltip: None,
        shortcut: None,
        reason: None,
        on_click: None,
        focus: None,
        debug_selector: None,
        accessible_name: None,
        tab_stop: true,
        shrink: false,
    }
}

impl FmButton {
    /// The accent-filled button.
    #[must_use]
    pub fn primary(mut self) -> Self {
        self.variant = Variant::Primary;
        self
    }

    /// The default look, spelled out.
    #[must_use]
    pub fn secondary(mut self) -> Self {
        self.variant = Variant::Secondary;
        self
    }

    /// Transparent until hovered.
    #[must_use]
    pub fn quiet(mut self) -> Self {
        self.variant = Variant::Quiet;
        self
    }

    /// A destructive action: `danger` text and outline, no fill.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.variant = Variant::Danger;
        self
    }

    /// Lets the button shrink to its container, the label ending in an
    /// ellipsis when it does not fit (the icons keep their room).
    #[must_use]
    pub fn shrink(mut self) -> Self {
        self.shrink = true;
        self
    }

    /// An icon before the label, 4 px apart.
    #[must_use]
    pub fn icon(mut self, name: IconName) -> Self {
        self.icon = Some(name);
        self
    }

    /// Rotates the button's icon 180 degrees (a chevron that points the other
    /// way): the leading icon, or the trailing one when that is the only one.
    #[must_use]
    pub fn icon_flip(mut self, flip: bool) -> Self {
        self.icon_flip = flip;
        self
    }

    /// With both icons, rotates the trailing one (instead of the leading one).
    #[must_use]
    pub fn flip_trailing(mut self, flip: bool) -> Self {
        self.flip_trailing = flip;
        self
    }

    /// `(leading flipped, trailing flipped)`.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn flips(&self) -> (bool, bool) {
        self.compute_flips()
    }

    #[cfg(not(any(test, feature = "test-support")))]
    fn flips(&self) -> (bool, bool) {
        self.compute_flips()
    }

    fn compute_flips(&self) -> (bool, bool) {
        let trailing = self.trailing.is_some()
            && (self.flip_trailing || (self.icon_flip && self.icon.is_none()));
        let leading = self.icon_flip && self.icon.is_some() && !self.flip_trailing;
        (leading, trailing)
    }

    /// An icon after the label (a menu button's chevron), 4 px apart.
    #[must_use]
    pub fn trailing_icon(mut self, name: IconName) -> Self {
        self.trailing = Some(name);
        self
    }

    /// Shows only the icon. The tooltip is the only visible name, so it is
    /// required here: there is no way to build an unlabelled icon button.
    #[must_use]
    pub fn icon_only(mut self, name: IconName, tooltip: impl Into<SharedString>) -> Self {
        self.icon = Some(name);
        self.label_visible = false;
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Disabled: muted, faded, and it ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Busy: work is running. Inert, full strength, the label unchanged, with
    /// a spinner in place of the icon.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// The tooltip (the shortcut, when set, is appended to it).
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Names the keyboard shortcut in the tooltip: "Shortcut: Ctrl+O".
    #[must_use]
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Why the button is inert, for the tooltip: part of it only while the
    /// button is disabled or busy ("Wait for the save to finish").
    #[must_use]
    pub fn reason(mut self, reason: Option<impl Into<SharedString>>) -> Self {
        self.reason = reason.map(Into::into);
        self
    }

    /// Runs on a click, or on Enter or Space while the button has focus.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Tracks `handle` as the button's focus handle, so a view can move focus
    /// to it (a dialog starts on Cancel).
    #[must_use]
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// Names the element for `VisualTestContext::debug_bounds` (debug builds
    /// only; the screenshot harness uses `.tag(..)` instead).
    #[must_use]
    pub fn debug_selector(mut self, name: impl Into<SharedString>) -> Self {
        self.debug_selector = Some(name.into());
        self
    }

    /// The accessible name, when it must say more than the visible label (a
    /// row's "Browse\u{2026}" that names its file). It starts with the label.
    #[must_use]
    pub fn accessible_name(mut self, name: impl Into<SharedString>) -> Self {
        self.accessible_name = Some(name.into());
        self
    }

    /// Whether Tab stops on the button (default `true`). A button inside a
    /// widget that is one Tab stop itself (a table row) turns it off: the mouse
    /// and the widget's own keys still reach it.
    #[must_use]
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// The accessible name: [`FmButton::accessible_name`], else the label.
    #[must_use]
    pub fn name(&self) -> &SharedString {
        self.accessible_name.as_ref().unwrap_or(&self.label)
    }

    /// The label drawn on the button; `None` for an icon-only button.
    #[must_use]
    pub fn visible_label(&self) -> Option<&SharedString> {
        self.label_visible.then_some(&self.label)
    }

    /// The tooltip text: the tooltip, the reason (only while disabled or busy)
    /// and the shortcut, composed by [`crate::text::button_tooltip`].
    #[must_use]
    pub fn tooltip_text(&self) -> Option<SharedString> {
        let reason = (self.disabled || self.busy)
            .then_some(self.reason.as_deref())
            .flatten();
        crate::text::button_tooltip(self.tooltip.as_deref(), reason, self.shortcut.as_deref())
            .map(Into::into)
    }

    /// Whether the button is busy.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.busy
    }

    /// Names the button for the harness and tests, recording its tooltip text
    /// ([`FmButton::tooltip_text`]) and its accessible name
    /// ([`FmButton::name`]) with the tag in test and `test-support`
    /// builds, so `fm_ui::probe::tooltip(name)` and `a11y_label(name)` read them. Shadows the blanket
    /// `Tag::tag`; call it on the `FmButton` itself (after
    /// `.into_any_element()` the trait's `tag` applies and no tooltip is
    /// recorded). Last in the chain.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn tag(
        self,
        name: impl Into<SharedString>,
    ) -> crate::probe::Tagged<<Self as IntoElement>::Element> {
        let tooltip = self.tooltip_text();
        let accessible = self.name().clone();
        crate::probe::tag_named(self, name, tooltip, Some(accessible))
    }

    /// The button, unchanged (tags are recorded only in test and harness builds).
    #[cfg(not(any(test, feature = "test-support")))]
    #[must_use]
    pub fn tag(self, name: impl Into<SharedString>) -> <Self as IntoElement>::Element {
        crate::probe::tag_with_tooltip(self, name, None)
    }
}

/// The builder of a tooltip over `text`, shared by every widget that has one.
pub fn tooltip_view(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

/// What a button wears: `(fill, text, border, hover and pressed fill, opacity)`.
///
/// Busy beats disabled. A busy button is working, not unavailable: the
/// disabled colours at full strength (the spinner and the full opacity are
/// what tell it from a disabled one). Quiet keeps no fill and no border.
#[must_use]
pub(crate) fn button_colors(
    variant: Variant,
    disabled: bool,
    busy: bool,
    p: &Palette,
) -> (Hsla, Hsla, Hsla, Hsla, f32) {
    let transparent = gpui::transparent_black();
    let quiet = variant == Variant::Quiet;
    let (fill, text, border, hover) = match variant {
        Variant::Secondary => (p.surface, p.text, p.border, p.surface_sunken),
        Variant::Primary => (p.accent, p.accent_text, p.accent, p.primary_hover),
        Variant::Quiet => (transparent, p.text, transparent, p.surface_sunken),
        Variant::Danger => (p.surface, p.danger, p.danger, p.surface_sunken),
    };
    if busy {
        if quiet {
            (transparent, p.text_muted, transparent, hover, 1.0)
        } else {
            (p.surface_sunken, p.text_muted, p.border, hover, 1.0)
        }
    } else if disabled && quiet {
        (
            transparent,
            p.text_muted,
            transparent,
            hover,
            QUIET_DISABLED_OPACITY,
        )
    } else if disabled {
        (
            p.surface_sunken,
            p.text_muted,
            p.border,
            hover,
            DISABLED_OPACITY,
        )
    } else {
        (fill, text, border, hover, 1.0)
    }
}

impl RenderOnce for FmButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.to_string();
        let tooltip = self.tooltip_text();
        let name = self.name().clone();
        crate::probe::record_named_control(self.into_button(cx), id, tooltip, Some(name))
    }
}

impl FmButton {
    /// The dressed gpui-component button, for widgets that attach their own
    /// behaviour to it (a menu button's or a reference picker's popover).
    ///
    /// It does not record the control (`probe::record_control`): a popover's
    /// trigger must be the `Button` itself. A caller that hands it to a
    /// popover records the control by wrapping its own whole element in
    /// `record_control`, with the button's id and [`FmButton::tooltip_text`].
    pub fn into_button(self, cx: &App) -> Button {
        let p = *palette(cx);
        let inert = self.disabled || self.busy;
        let (fill, text, border, hover, opacity) =
            button_colors(self.variant, self.disabled, self.busy, &p);
        let hover = if inert { fill } else { hover };

        let variant = ButtonCustomVariant::new(cx)
            .color(border)
            .foreground(text)
            .hover(hover)
            .active(hover);

        let tooltip = self.tooltip_text();
        let (flip_leading, flip_trailing) = self.flips();
        let leading = if self.busy {
            Some(
                Spinner::new()
                    .with_size(Size::Size(px(FONT_SIZE_MD * REM)))
                    .color(text)
                    .into_any_element(),
            )
        } else {
            self.icon.map(|name| {
                let icon = icon(name).text_color(text);
                if flip_leading {
                    icon.rotate(gpui::radians(std::f32::consts::PI))
                } else {
                    icon
                }
                .into_any_element()
            })
        };
        let shrink = self.shrink;
        let content = h_flex()
            .gap(px(SPACE_1))
            .items_center()
            .when(shrink, |row| row.min_w_0().max_w_full())
            .when_some(leading, ParentElement::child)
            .when(self.label_visible, |row| {
                row.child(
                    gpui::div()
                        .when(shrink, |label| label.min_w_0().truncate())
                        .when(!shrink, gpui::Styled::whitespace_nowrap)
                        .child(self.label.clone()),
                )
            })
            .when_some(self.trailing, |row, name| {
                let icon = icon(name).text_color(text);
                row.child(if flip_trailing {
                    icon.rotate(gpui::radians(std::f32::consts::PI))
                } else {
                    icon
                })
            });

        let on_click = self.on_click.filter(|_| !inert);
        let selector = self.debug_selector;
        Button::new(self.id)
            .custom(variant)
            .accessibility_label(self.accessible_name.unwrap_or(self.label))
            .tab_stop(self.tab_stop)
            .h(px(HEIGHT))
            .min_w(px(MIN_SIZE))
            .min_h(px(MIN_SIZE))
            .px(px(SPACE_3))
            .py(px(SPACE_1))
            .when(shrink, |b| b.min_w_0().max_w_full())
            .border_1()
            .border_color(border)
            .bg(fill)
            .text_color(text)
            .opacity(opacity)
            .rounded(px(RADIUS))
            .disabled(self.disabled && !self.busy)
            .child(content)
            .when_some(self.focus, |b, handle| b.track_focus(&handle))
            .when_some(tooltip, Button::tooltip)
            .when_some(on_click, |b, handler| {
                b.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .when_some(selector, |b, name| {
                b.debug_selector(move || name.to_string())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_is_appended_to_the_tooltip() {
        let b = button("b", "Open")
            .tooltip("Open a file")
            .shortcut("Ctrl+O");
        assert_eq!(
            b.tooltip_text().as_deref(),
            Some("Open a file. Shortcut: Ctrl+O")
        );
        let b = button("b", "Open").shortcut("Ctrl+O");
        assert_eq!(b.tooltip_text().as_deref(), Some("Shortcut: Ctrl+O"));
        assert_eq!(button("b", "Open").tooltip_text(), None);
    }

    #[test]
    fn reason_shows_only_when_inert() {
        let make = || {
            button("b", "Open")
                .tooltip("Choose a file")
                .shortcut("Ctrl+O")
                .reason(Some("Wait for the save to finish"))
        };
        assert_eq!(
            make().tooltip_text().as_deref(),
            Some("Choose a file. Shortcut: Ctrl+O")
        );
        let full = "Choose a file. Wait for the save to finish. Shortcut: Ctrl+O";
        assert_eq!(make().disabled(true).tooltip_text().as_deref(), Some(full));
        assert_eq!(make().busy(true).tooltip_text().as_deref(), Some(full));
        assert_eq!(
            button("b", "Open")
                .disabled(true)
                .reason(None::<&str>)
                .tooltip_text(),
            None
        );
    }

    #[test]
    fn accessible_name_defaults_to_the_label_and_tab_stop_to_on() {
        let b = button("b", "Browse\u{2026}");
        assert_eq!(&**b.name(), "Browse\u{2026}");
        assert!(b.tab_stop);
        let b = b
            .accessible_name("Browse\u{2026} for gateway.conf")
            .tab_stop(false);
        assert_eq!(&**b.name(), "Browse\u{2026} for gateway.conf");
        assert!(!b.tab_stop);
    }

    #[test]
    fn trailing_icon_flips() {
        let b = button("b", "Show").trailing_icon(IconName::ChevronDown);
        assert_eq!(b.flips(), (false, false));
        assert_eq!(b.icon_flip(true).flips(), (false, true));
        let both = button("b", "Show")
            .icon(IconName::X)
            .trailing_icon(IconName::ChevronDown);
        assert_eq!(both.icon_flip(true).flips(), (true, false));
        let both = button("b", "Show")
            .icon(IconName::X)
            .trailing_icon(IconName::ChevronDown)
            .icon_flip(true)
            .flip_trailing(true);
        assert_eq!(both.flips(), (false, true));
        let lead = button("b", "Show").icon(IconName::X).icon_flip(true);
        assert_eq!(lead.flips(), (true, false));
    }

    #[test]
    fn icon_only_hides_the_label_and_requires_a_tooltip() {
        let b = button("b", "Dismiss").icon_only(IconName::X, "Dismiss");
        assert_eq!(b.visible_label(), None);
        assert_eq!(b.tooltip_text().as_deref(), Some("Dismiss"));
        assert_eq!(
            button("b", "Open").visible_label().map(AsRef::as_ref),
            Some("Open")
        );
    }

    #[test]
    fn busy_button_colours() {
        use gpui_component::ThemeMode;
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let p = Palette::new(mode);
            let clear = gpui::transparent_black();
            for variant in [
                Variant::Secondary,
                Variant::Primary,
                Variant::Quiet,
                Variant::Danger,
            ] {
                let quiet = variant == Variant::Quiet;
                let (fill, text, border) = if quiet {
                    (clear, p.text_muted, clear)
                } else {
                    (p.surface_sunken, p.text_muted, p.border)
                };
                // Busy: the disabled colours at full strength, even if also disabled.
                for disabled in [false, true] {
                    let got = button_colors(variant, disabled, true, &p);
                    assert_eq!(
                        (got.0, got.1, got.2, got.4),
                        (fill, text, border, 1.0),
                        "busy {variant:?} disabled={disabled}"
                    );
                }
                // Disabled: unchanged, faded.
                let got = button_colors(variant, true, false, &p);
                let opacity = if quiet {
                    QUIET_DISABLED_OPACITY
                } else {
                    DISABLED_OPACITY
                };
                assert_eq!(
                    (got.0, got.1, got.2, got.4),
                    (fill, text, border, opacity),
                    "disabled {variant:?}"
                );
            }
            // Enabled primary keeps the accent fill.
            let got = button_colors(Variant::Primary, false, false, &p);
            assert_eq!((got.0, got.1, got.4), (p.accent, p.accent_text, 1.0));
        }
    }
}
