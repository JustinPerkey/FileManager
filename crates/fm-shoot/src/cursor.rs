//! Keeping the real mouse cursor off the window being captured.
//!
//! The OS sends a window real mouse moves while the cursor is over it, so a
//! hover highlight or tooltip could leak into a capture. [`park`] moves the
//! cursor to a corner of the primary display that the window will not cover,
//! before the window opens; [`position`] reads it back so `drive` can check it
//! stayed there. The geometry ([`park_point`]) is pure and tested on every
//! platform; the effect is Windows only and a no-op elsewhere (capture is
//! Windows only anyway).
//!
//! This module holds the harness's one `unsafe` code: the Win32 cursor calls.

/// A rectangle in physical screen pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub(crate) fn contains(self, point: (i32, i32)) -> bool {
        point.0 >= self.x
            && point.0 < self.x.saturating_add(self.width)
            && point.1 >= self.y
            && point.1 < self.y.saturating_add(self.height)
    }
}

/// The margin around the window's client rectangle that the cursor must stay
/// outside of: the frame and the title bar.
pub(crate) const MARGIN: i32 = 64;

/// The rectangle a window of `size` (logical pixels, 100% scale) occupies when
/// GPUI centres it on `screen`, grown by [`MARGIN`] on every side.
pub(crate) fn window_rect(screen: Rect, size: (f32, f32)) -> Rect {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "window sizes are small, positive and rounded"
    )]
    let (w, h) = (size.0.round() as i32, size.1.round() as i32);
    Rect {
        x: screen.x + (screen.width - w) / 2 - MARGIN,
        y: screen.y + (screen.height - h) / 2 - MARGIN,
        width: w + 2 * MARGIN,
        height: h + 2 * MARGIN,
    }
}

/// The first screen corner (top-left, top-right, bottom-left, bottom-right,
/// each one pixel inside the screen) that is outside `avoid`, or `None` if
/// `avoid` covers all four.
pub(crate) fn park_point(screen: Rect, avoid: Rect) -> Option<(i32, i32)> {
    let (left, top) = (screen.x + 1, screen.y + 1);
    let (right, bottom) = (screen.x + screen.width - 2, screen.y + screen.height - 2);
    [(left, top), (right, top), (left, bottom), (right, bottom)]
        .into_iter()
        .find(|corner| !avoid.contains(*corner))
}

/// The primary display, or `None` off Windows.
pub(crate) fn screen() -> Option<Rect> {
    imp::screen()
}

/// Moves the real cursor to `point` and checks it got there.
///
/// # Errors
/// If the cursor could not be moved or did not stay.
pub(crate) fn park(point: (i32, i32)) -> Result<(), String> {
    imp::park(point)
}

/// Where the real cursor is, or `None` off Windows or if it cannot be read.
pub(crate) fn position() -> Option<(i32, i32)> {
    imp::position()
}

#[cfg(windows)]
mod imp {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetSystemMetrics, SetCursorPos, SM_CXSCREEN, SM_CYSCREEN,
    };

    use super::Rect;

    pub(super) fn screen() -> Option<Rect> {
        // SAFETY: GetSystemMetrics takes an index and has no preconditions.
        let (width, height) =
            unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        (width > 0 && height > 0).then_some(Rect {
            x: 0,
            y: 0,
            width,
            height,
        })
    }

    pub(super) fn position() -> Option<(i32, i32)> {
        let mut p = POINT::default();
        // SAFETY: `p` is a valid, writable POINT for the whole call.
        unsafe { GetCursorPos(&raw mut p) }.ok()?;
        Some((p.x, p.y))
    }

    pub(super) fn park(point: (i32, i32)) -> Result<(), String> {
        // SAFETY: SetCursorPos takes two integers and has no preconditions.
        unsafe { SetCursorPos(point.0, point.1) }
            .map_err(|e| format!("could not move the mouse cursor: {e}"))?;
        match position() {
            Some(now) if now == point => Ok(()),
            Some(now) => Err(format!(
                "the mouse cursor did not stay at {point:?}; it is at {now:?}"
            )),
            None => Err("could not read the mouse cursor position".into()),
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Rect;

    pub(super) fn screen() -> Option<Rect> {
        None
    }

    pub(super) fn position() -> Option<(i32, i32)> {
        None
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "the Windows version can fail; the signatures match"
    )]
    pub(super) fn park(_point: (i32, i32)) -> Result<(), String> {
        Ok(())
    }
}
