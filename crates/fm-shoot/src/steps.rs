//! Playing a scenario's [`Step`]s against a window. Everything here is
//! synchronous and works on a real window and on a test window alike: input
//! goes through `Window::dispatch_event`, and a selector resolves through the
//! tag registry ([`fm_ui::probe`]). Waiting (`WaitIdle`, `Wait`) is the
//! caller's: it differs between the real run loop and a test context.

use std::path::PathBuf;

use gpui::{
    point, AnyWindowHandle, App, Entity, ExternalPaths, FileDropEvent, Keystroke, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window,
};
use gpui_component::Root;

use super::Step;
use fm_app::app::shell::Shell;
use fm_ui::probe;

/// The shell inside `handle`'s `Root`.
pub fn shell_of(handle: AnyWindowHandle, cx: &mut App) -> Result<Entity<Shell>, String> {
    let root = handle
        .downcast::<Root>()
        .ok_or("the window's root is not a Root")?;
    root.update(cx, |root, _, _| {
        root.view().clone().downcast::<Shell>().ok()
    })
    .map_err(|e| format!("window is gone: {e:#}"))?
    .ok_or_else(|| "the window's root view is not the Shell".to_string())
}

/// The centre of the element tagged `selector`, or an error naming it.
pub fn center_of(selector: &str) -> Result<Point<Pixels>, String> {
    probe::bounds(selector)
        .map(|b| b.center())
        .ok_or_else(|| format!("tag not found: {selector}"))
}

fn paths(list: &[&str]) -> ExternalPaths {
    ExternalPaths(list.iter().map(PathBuf::from).collect())
}

fn dispatch(window: &mut Window, event: impl gpui::InputEvent, cx: &mut App) {
    let _ = window.dispatch_event(event.to_platform_input(), cx);
}

fn inside(window: &Window) -> Point<Pixels> {
    let size = window.viewport_size();
    point(size.width / 2.0, size.height / 2.0)
}

/// Plays one step. `WaitIdle` and `Wait` do nothing here.
///
/// # Errors
/// A selector that does not resolve, a keystroke that does not parse, a
/// missing tool or a window that is gone, with the reason.
pub fn apply(step: &Step, handle: AnyWindowHandle, cx: &mut App) -> Result<(), String> {
    match step {
        Step::WaitIdle | Step::Wait(_) | Step::WaitFor(_) => Ok(()),
        Step::SelectTool(id) => {
            let shell = shell_of(handle, cx)?;
            on_window(handle, cx, |window, cx| {
                shell.update(cx, |shell, cx| shell.select(*id, window, cx));
                Ok(())
            })
        }
        Step::Click(_) | Step::Keys(_) | Step::Type(_) => input(step, handle, cx),
        Step::DragEnter(list) => on_window(handle, cx, |window, cx| {
            let position = inside(window);
            dispatch(
                window,
                FileDropEvent::Entered {
                    position,
                    paths: paths(list),
                },
                cx,
            );
            dispatch(window, FileDropEvent::Pending { position }, cx);
            Ok(())
        }),
        Step::Drop(list) => on_window(handle, cx, |window, cx| {
            let position = inside(window);
            dispatch(
                window,
                FileDropEvent::Entered {
                    position,
                    paths: paths(list),
                },
                cx,
            );
            dispatch(window, FileDropEvent::Pending { position }, cx);
            dispatch(window, FileDropEvent::Submit { position }, cx);
            Ok(())
        }),
        Step::Watcher(id) => {
            let shell = shell_of(handle, cx)?;
            on_window(handle, cx, |window, cx| {
                shell.update(cx, |shell, cx| {
                    let slot = shell
                        .tools()
                        .iter()
                        .find(|s| s.id == *id)
                        .ok_or_else(|| format!("no such tool: {}", id.id()))?;
                    slot.hooks.inject_file_changed(window, cx);
                    Ok(())
                })
            })
        }
        Step::Call(f) => on_window(handle, cx, |window, cx| {
            f(window, cx);
            Ok(())
        }),
    }
}

/// The pointer and keyboard steps.
fn input(step: &Step, handle: AnyWindowHandle, cx: &mut App) -> Result<(), String> {
    match step {
        Step::Click(selector) => {
            let at = center_of(selector)?;
            on_window(handle, cx, |window, cx| {
                dispatch(
                    window,
                    MouseMoveEvent {
                        position: at,
                        pressed_button: None,
                        modifiers: Modifiers::none(),
                    },
                    cx,
                );
                dispatch(
                    window,
                    MouseDownEvent {
                        button: MouseButton::Left,
                        position: at,
                        modifiers: Modifiers::none(),
                        click_count: 1,
                        first_mouse: false,
                    },
                    cx,
                );
                dispatch(
                    window,
                    MouseUpEvent {
                        button: MouseButton::Left,
                        position: at,
                        modifiers: Modifiers::none(),
                        click_count: 1,
                    },
                    cx,
                );
                Ok(())
            })
        }
        Step::Keys(keys) => {
            let parsed = keys
                .split_whitespace()
                .map(|k| Keystroke::parse(k).map_err(|e| format!("bad keystroke {k:?}: {e}")))
                .collect::<Result<Vec<_>, _>>()?;
            on_window(handle, cx, |window, cx| {
                for keystroke in parsed {
                    window.dispatch_keystroke(keystroke, cx);
                }
                Ok(())
            })
        }
        Step::Type(text) => on_window(handle, cx, |window, cx| {
            for c in text.chars() {
                let key = c.to_string();
                window.dispatch_keystroke(
                    Keystroke {
                        modifiers: Modifiers::none(),
                        key: key.to_lowercase(),
                        key_char: Some(key),
                    },
                    cx,
                );
            }
            Ok(())
        }),
        _ => Ok(()),
    }
}

fn on_window(
    handle: AnyWindowHandle,
    cx: &mut App,
    f: impl FnOnce(&mut Window, &mut App) -> Result<(), String>,
) -> Result<(), String> {
    handle
        .update(cx, |_, window, cx| f(window, cx))
        .map_err(|e| format!("window is gone: {e:#}"))?
}

/// Test-side player: plays steps on a `VisualTestContext` as the real one
/// does. It draws no frame between steps; only a wait (or a click waiting
/// for its tag) runs the loop. Like the real player's, its tag wait forces a
/// redraw and needs a frame begun after the wait. Time is real, because the models load on
/// worker threads.
///
/// Its `WaitIdle` is a fixed 100 ms pass of the loop (`pass(vcx, 100)`). That
/// only approximates the real `WaitIdle` (three presented frames, each after a
/// 30 ms pause), so a scenario that passes under `test_player` can still fail
/// to settle in the real harness.
#[cfg(test)]
pub mod test_player {
    use std::time::{Duration, Instant};

    use gpui::{AnyWindowHandle, VisualTestContext};

    use super::{apply, Step};
    use fm_ui::probe;

    /// Runs the loop for `ms` milliseconds.
    pub fn pass(vcx: &mut VisualTestContext, ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            vcx.run_until_parked();
            std::thread::sleep(Duration::from_millis(10));
        }
        vcx.run_until_parked();
    }

    /// Forces frames until `tag` is drawn in the latest one and that frame
    /// began after the call, up to `limit`.
    ///
    /// # Errors
    /// `tag not found: <tag>` after `limit`.
    pub fn wait_for_tag(
        vcx: &mut VisualTestContext,
        tag: &'static str,
        limit: Duration,
    ) -> Result<(), String> {
        let start = probe::frame();
        let end = Instant::now() + limit;
        loop {
            vcx.update(|window, _| window.refresh());
            vcx.run_until_parked();
            if probe::frame() > start && probe::bounds(tag).is_some() {
                return Ok(());
            }
            if Instant::now() >= end {
                return Err(format!("tag not found: {tag}"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Plays `step`.
    ///
    /// # Errors
    /// What the real player fails with.
    pub fn play(
        vcx: &mut VisualTestContext,
        handle: AnyWindowHandle,
        step: &'static Step,
    ) -> Result<(), String> {
        match step {
            Step::Wait(ms) => pass(vcx, *ms),
            Step::WaitIdle => pass(vcx, 100),
            Step::WaitFor(tag) => wait_for_tag(vcx, tag, Duration::from_secs(5))?,
            Step::Click(tag) => {
                wait_for_tag(vcx, tag, Duration::from_secs(5))?;
                vcx.cx.update(|cx| apply(step, handle, cx))?;
            }
            other => vcx.cx.update(|cx| apply(other, handle, cx))?,
        }
        Ok(())
    }

    /// The settle the real player does before it captures.
    pub fn settle(vcx: &mut VisualTestContext) {
        pass(vcx, 100);
    }
}
