//! The sheet's units: the leaf rows whose gaps are the only places the sheet's
//! top edge may rest after a jump link scrolled it (see
//! `DbmanagerView::jump_to_section`).
//!
//! Layout is read, not guessed: every container whose children are rows asks
//! for `on_children_prepainted`, which pushes the children's window bounds
//! here. The list is cleared when the view renders and refilled while the
//! frame prepaints, so it always describes the frame drawn last. A recorded
//! rectangle that holds another one is a container, not a unit, and is
//! dropped when the units are read.

use std::cell::RefCell;

use gpui::{App, Bounds, Div, Pixels, Window};

/// Two edges closer than this are the same edge.
const EPSILON: f32 = 0.5;

thread_local! {
    /// The bounds the last prepaint recorded (the UI runs on one thread).
    static RECORDED: RefCell<Vec<Bounds<Pixels>>> = const { RefCell::new(Vec::new()) };
    /// The focusable headings of the last prepaint, by tag id.
    static HEADINGS: RefCell<Vec<(String, Bounds<Pixels>)>> = const { RefCell::new(Vec::new()) };
}

/// Forgets what the last frame recorded; the view calls it at the start of
/// its render.
pub fn clear() {
    RECORDED.with_borrow_mut(Vec::clear);
    HEADINGS.with_borrow_mut(Vec::clear);
}

fn record(children: Vec<Bounds<Pixels>>, _: &mut Window, _: &mut App) {
    RECORDED.with_borrow_mut(|all| all.extend(children));
}

/// Records the bounds of a heading's content under `id`.
pub fn record_heading(id: String) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
    move |children, _, _| {
        if let Some(first) = children.first() {
            HEADINGS.with_borrow_mut(|all| all.push((id.clone(), *first)));
        }
    }
}

/// The bounds the heading `id` drew, if it was drawn.
#[must_use]
pub fn heading(id: &str) -> Option<Bounds<Pixels>> {
    HEADINGS.with_borrow(|all| all.iter().find(|(k, _)| k == id).map(|(_, b)| *b))
}

/// Replaces what the last frame recorded for the heading `id`.
#[cfg(test)]
pub fn set_heading(id: &str, bounds: Bounds<Pixels>) {
    HEADINGS.with_borrow_mut(|all| {
        all.retain(|(k, _)| k != id);
        all.push((id.to_owned(), bounds));
    });
}

/// A container whose children are units.
pub trait Units {
    /// Records the bounds of this container's children as unit candidates.
    #[must_use]
    fn units(self) -> Self;
}

impl Units for Div {
    fn units(self) -> Self {
        self.on_children_prepainted(record)
    }
}

/// The units of the last frame as `(top, bottom)`, in window coordinates,
/// ordered from the top. A rectangle that contains another is a container
/// and is left out; equal rectangles count once.
#[must_use]
pub fn leaves() -> Vec<(Pixels, Pixels)> {
    let mut spans: Vec<(Pixels, Pixels)> = RECORDED.with_borrow(|all| {
        all.iter()
            .filter(|b| b.size.height > Pixels::ZERO)
            .map(|b| (b.top(), b.bottom()))
            .collect()
    });
    spans.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    spans.dedup_by(|a, b| {
        (a.0 - b.0).abs() <= gpui::px(EPSILON) && (a.1 - b.1).abs() <= gpui::px(EPSILON)
    });
    let eps = gpui::px(EPSILON);
    spans
        .iter()
        .copied()
        .filter(|(top, bottom)| {
            !spans.iter().any(|(t, b)| {
                (*t, *b) != (*top, *bottom)
                    && *t >= *top - eps
                    && *b <= *bottom + eps
                    && ((*t - *top).abs() > eps || (*b - *bottom).abs() > eps)
            })
        })
        .collect()
}

/// How far the content must move down so that the unit cut by `edge` (the
/// viewport's top) starts at the edge; `None` when no unit is cut, or when
/// the move would push `target_bottom` below `viewport_bottom`.
#[must_use]
pub fn snap_delta(
    units: &[(Pixels, Pixels)],
    edge: Pixels,
    viewport_bottom: Pixels,
    target_bottom: Option<Pixels>,
) -> Option<Pixels> {
    let eps = gpui::px(EPSILON);
    let (top, _) = units
        .iter()
        .find(|(top, bottom)| *top < edge - eps && *bottom > edge + eps)?;
    let delta = edge - *top;
    if target_bottom.is_some_and(|b| b + delta > viewport_bottom) {
        return None;
    }
    Some(delta)
}
