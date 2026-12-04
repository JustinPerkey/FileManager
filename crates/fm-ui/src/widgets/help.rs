//! Field help: a wrapping tooltip for a label, and the focus tip a field shows
//! while its editor has focus.
//!
//! Both draw gpui-component's tooltip box (popover fill, `border`, radius,
//! `text_sm`, `shadow_md`), so a help tooltip, a button tooltip and a focus tip
//! look alike. A button's tooltip cannot wrap (gpui-component gives it no
//! width); the help tooltip gives long text a definite width of
//! [`HELP_MAX_WIDTH`].

use gpui::prelude::*;
use gpui::{
    canvas, deferred, div, px, Anchor, AnyView, App, AvailableSpace, Font, Pixels, SharedString,
    TextRun, Window,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::ActiveTheme as _;

use crate::probe::Tag as _;

/// The width at which help text wraps, in px.
pub const HELP_MAX_WIDTH: f32 = 360.0;

/// The tooltip's text size, in rem (`text_sm`).
const TEXT_SM_REM: f32 = 0.875;

/// The width of the widest line of `text` at the tooltip's text size.
fn widest_line(text: &str, window: &Window, cx: &App) -> Pixels {
    let font_size = gpui::rems(TEXT_SM_REM).to_pixels(window.rem_size());
    let font = Font {
        family: cx.theme().font_family.clone(),
        ..window.text_style().font()
    };
    let color = cx.theme().popover_foreground;
    text.split('\n')
        .map(|line| {
            let run = TextRun {
                len: line.len(),
                font: font.clone(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .layout_line(line, font_size, &[run], None)
                .width
        })
        .fold(px(0.0), Pixels::max)
}

/// The builder of a help tooltip over `text`, for `.tooltip(..)` on a label.
///
/// Line breaks are kept. When the widest line is wider than
/// [`HELP_MAX_WIDTH`], the text gets that width and wraps; shorter text keeps
/// its natural width.
pub fn help_tooltip(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        let wraps = widest_line(&text, window, cx) > px(HELP_MAX_WIDTH);
        let text = text.clone();
        Tooltip::element(move |_, _| {
            let body = div()
                .debug_selector(|| "help-tooltip-text".into())
                .child(text.clone());
            if wraps {
                body.w(px(HELP_MAX_WIDTH)).whitespace_normal()
            } else {
                body.whitespace_nowrap()
            }
        })
        .build(window, cx)
    }
}

/// The tip a field draws while its editor has focus: the help tooltip's box,
/// above the label it is the first child of (its bottom-left on the label's
/// top-left), below the label when there is no room above. It takes no focus
/// and no pointer events, and appears without delay or animation.
#[derive(IntoElement)]
pub struct FocusTip {
    text: SharedString,
    tag: Option<SharedString>,
}

impl FocusTip {
    /// A tip showing `text`.
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            tag: None,
        }
    }

    /// Names the tip's box for tests and the harness (test and `test-support`
    /// builds only).
    #[must_use]
    pub fn tag(mut self, name: impl Into<SharedString>) -> Self {
        if cfg!(any(test, feature = "test-support")) {
            self.tag = Some(name.into());
        }
        self
    }
}

impl RenderOnce for FocusTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wraps = widest_line(&self.text, window, cx) > px(HELP_MAX_WIDTH);
        let theme = cx.theme();
        let tip = div()
            .font_family(theme.font_family.clone())
            .bg(theme.tokens.popover)
            .text_color(theme.popover_foreground)
            .border_1()
            .border_color(theme.border)
            .shadow_md()
            .rounded(theme.radius)
            .py_0p5()
            .px_2()
            .text_sm()
            .child(
                if wraps {
                    div().w(px(HELP_MAX_WIDTH)).whitespace_normal()
                } else {
                    div().whitespace_nowrap()
                }
                .child(self.text),
            );
        let tip = match self.tag {
            Some(name) => tip.tag(name).into_any_element(),
            None => tip.into_any_element(),
        };
        // The canvas fills the label (absolute, the parent's own box) and
        // draws the tip against that box: above it, or below when it does not
        // fit above. It paints nothing itself and takes no hit test.
        let mut tip = Some(tip);
        canvas(
            move |bounds, window, cx| {
                let mut tip = deferred(
                    gpui::anchored()
                        .anchor(Anchor::BottomLeft)
                        .attach(bounds, Anchor::TopLeft)
                        .snap_to_window()
                        .child(tip.take().expect("prepaint runs once")),
                )
                .into_any_element();
                tip.prepaint_as_root(bounds.origin, AvailableSpace::min_size(), window, cx);
                tip
            },
            |_, mut tip, window, cx| tip.paint(window, cx),
        )
        .absolute()
        .size_full()
    }
}
