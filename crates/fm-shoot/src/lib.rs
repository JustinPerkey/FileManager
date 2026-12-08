//! The screenshot harness (crate `fm-shoot`): renders the real GPUI app to PNG
//! from named scenarios, unattended. It is driven by the `filemanager-shoot`
//! binary and is never part of the release exe.
//!
//! A [`Scenario`] names a PNG, a window size, a setup hook (fixture backends,
//! scripted platform answers), the [`Step`]s to play and an optional element
//! to crop to. [`run_scenario`] starts a fresh app for it, plays the steps,
//! waits for the window to settle and writes `<out>/<prefix><name>.png`. One
//! app per scenario, one process per scenario in the binary, so scenarios
//! cannot see each other's state.
//!
//! Notes on how this differs from the plan's wording:
//!
//! - A "debug selector" is a tag, [`fm_ui::probe::Tag::tag`]. GPUI's
//!   `debug_selector` can only be read from a test context, not from a real
//!   window, and capture needs a real window (GPUI has no headless renderer on
//!   Windows). A view that a scenario clicks or clips calls `.tag("name")` on
//!   the element. Only tags drawn in the latest frame resolve (see
//!   [`fm_ui::probe`]), in debug and release builds of the harness. CI
//!   builds the harness in the dev profile.
//! - [`run_scenario`] builds the app with `init_app` and `open_main_window`
//!   rather than `run_with`: `run_with` opens the window at the default size
//!   and owns the run loop, but each scenario needs its own window size and
//!   setup (fixtures, scripted platform) and a task of its own on the loop.
//! - `Step::WaitIdle` is a fixed settle: three consecutive frames have been
//!   presented with a short pause before each. It does not await `Worker`
//!   jobs, thread jobs or async loads (GPUI exposes no "no task is pending"),
//!   so a scenario waits for the state such a job produces with
//!   `Step::WaitFor(tag)` on a tag that only that state draws. `Step::Wait(ms)`
//!   is for timed states (progress) and for the tools whose fixtures still say
//!   to use it.
//! - `WaitFor`, `Click` and a scenario's `clip` accept a tag only from a frame
//!   begun after the wait (`probe::frame` advanced), forcing that frame with
//!   `Window::refresh`; the test player applies the same rule.
//! - `--dark` renders every scenario in the dark theme: [`run_scenario`]
//!   forces it with `theme::set_override` before the window opens, so even the
//!   first frame is dark. Without it the theme follows the system.
//! - Capture is Windows only: elsewhere GPUI cannot render to an image.

pub mod cli;
pub mod compare;
pub(crate) mod cursor;
pub mod manual;
pub(crate) mod steps;

pub mod scenarios;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui::{AnyWindowHandle, App, AsyncApp, Bounds, Pixels};
use gpui_component::ThemeMode;

use fm_app::tools::ToolId;
use fm_app::AppSetup;
use fm_ui::assets;
use fm_ui::probe;
use fm_ui::theme;

/// One scripted state of the app and the PNG it produces.
pub struct Scenario {
    /// The PNG's stem, for example `pipeline-chosen`.
    pub name: &'static str,
    /// The window's size in logical pixels: 1000x700 by default, 1366x800 for
    /// the Tar Packager.
    pub size: (f32, f32),
    /// Chooses fixtures and scripts the platform's answers.
    pub setup: fn(&mut AppSetup),
    pub steps: &'static [Step],
    /// A tag: crop the PNG to that element's bounds (no margin).
    pub clip: Option<&'static str>,
}

/// One action of a scenario.
pub enum Step {
    SelectTool(ToolId),
    /// Click the centre of the element with this tag.
    Click(&'static str),
    /// Keystrokes in GPUI syntax, space separated: `ctrl-alt-shift-d`.
    Keys(&'static str),
    /// Characters typed into the focused input.
    Type(&'static str),
    /// Files enter the window (the drop overlay shows).
    DragEnter(&'static [&'static str]),
    /// Files are dropped on the window.
    Drop(&'static [&'static str]),
    /// Injects a "file changed on disk" signal into the tool's model.
    Watcher(ToolId),
    /// Escape hatch: drive a model directly.
    Call(fn(&mut gpui::Window, &mut App)),
    /// Run until the window has settled.
    WaitIdle,
    /// Run frames until the element with this tag is drawn (up to
    /// [`TAG_LIMIT`]). A frame drawn after the step began is required (the
    /// wait forces one), so a state the previous step changed synchronously
    /// is the one the tag is read from. Use it after `SelectTool` before a
    /// step that clicks no tag (`Drop`, `DragEnter`, `Watcher`): a tool other than the first loads
    /// on a worker thread, so its view is not drawn yet. `Click` and a
    /// scenario's `clip` wait for their own tag.
    WaitFor(&'static str),
    /// Wait this many milliseconds, for timed states (progress).
    Wait(u64),
}

/// Every scenario, in registry order.
#[must_use]
pub fn scenarios() -> Vec<Scenario> {
    scenarios::all()
}

/// The longest any wait may take.
const WAIT_LIMIT: Duration = Duration::from_secs(30);
/// How long the first frame gets to settle (font loading, SVG rasterisation).
const FIRST_FRAME: Duration = Duration::from_millis(1500);
/// The longest a `Click`, a `clip` or `WaitFor` waits for its tag to be drawn.
const TAG_LIMIT: Duration = Duration::from_secs(5);
/// The pause before each of the frames `WaitIdle` observes.
const IDLE_PAUSE: Duration = Duration::from_millis(30);
/// How many consecutive frames `WaitIdle` observes.
const IDLE_FRAMES: usize = 3;

/// The reason a scenario failed, ready for a `FAIL <name>: <reason>` line.
pub type Failure = String;

/// Runs `scenario` in a fresh app and writes its PNG. Blocks until the app has
/// quit. Returns the PNG's path. `dark` forces the dark theme from the first
/// frame; otherwise the theme follows the system.
///
/// # Errors
/// The first thing that went wrong: a selector that does not resolve, a wait
/// that timed out, a display scale other than 100%, a capture or write
/// failure, a window that did not open.
pub fn run_scenario(
    scenario: &Scenario,
    out_dir: &Path,
    prefix: &str,
    dark: bool,
) -> Result<PathBuf, Failure> {
    probe::reset();
    // Fixtures and a scripted platform: no real dialogs, no real files.
    let mut setup = AppSetup::for_tests();
    (scenario.setup)(&mut setup);
    let result: Rc<RefCell<Option<Result<PathBuf, Failure>>>> = Rc::default();
    let result_in = result.clone();
    let target = out_dir.join(format!("{prefix}{}.png", scenario.name));
    let (size, steps, clip) = (scenario.size, scenario.steps, scenario.clip);
    gpui_platform::application()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            // Before the window exists, so it never sees the real cursor.
            if let Err(e) = park_cursor(size) {
                *result_in.borrow_mut() = Some(Err(e));
                cx.quit();
                return;
            }
            init_scenario_app(cx, setup, dark);
            let opening = fm_app::open_main_window(cx, size);
            cx.spawn(async move |cx| {
                let handle = match opening.await {
                    Ok(handle) => handle,
                    Err(e) => {
                        *result_in.borrow_mut() =
                            Some(Err(format!("could not open the window: {e:#}")));
                        cx.update(|cx| cx.quit());
                        return;
                    }
                };
                let any: AnyWindowHandle = handle.into();
                let outcome = drive(cx, any, size, steps, clip, &target).await;
                *result_in.borrow_mut() = Some(outcome.map(|()| target));
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    let outcome = result.borrow_mut().take();
    outcome.unwrap_or_else(|| Err("the app quit before the scenario finished".into()))
}

/// Parks the real mouse cursor at a corner of the primary display outside the
/// window a scenario of `size` will open (see [`cursor`]). A no-op off Windows.
fn park_cursor(size: (f32, f32)) -> Result<(), Failure> {
    let Some(screen) = cursor::screen() else {
        return Ok(());
    };
    let avoid = cursor::window_rect(screen, size);
    let Some(point) = cursor::park_point(screen, avoid) else {
        return Err(format!(
            "no point of the {}x{} display is outside the window; the display is too small for a {}x{} scenario",
            screen.width,
            screen.height,
            size.0.round(),
            size.1.round()
        ));
    };
    cursor::park(point)
}

/// Fails if the real cursor is inside the window (`bounds`, screen
/// coordinates): captures would show hover state. A no-op off Windows.
fn check_cursor_outside(bounds: Bounds<Pixels>) -> Result<(), Failure> {
    let Some((x, y)) = cursor::position() else {
        return Ok(());
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "screen coordinates are far below 2^24"
    )]
    let inside = bounds.contains(&gpui::point(gpui::px(x as f32), gpui::px(y as f32)));
    if inside {
        return Err(format!(
            "the mouse cursor is over the window at ({x}, {y}); captures would show hover state"
        ));
    }
    Ok(())
}

/// Fails if the window's client area (`actual`, logical pixels at 100% scale)
/// is smaller than the `requested` scenario size in either dimension, after
/// rounding both to whole pixels. A larger window passes: a crop is still right.
///
/// # Errors
/// The `FAIL` reason naming both sizes.
pub fn check_client_size(requested: (f32, f32), actual: (f32, f32)) -> Result<(), Failure> {
    let (rw, rh) = (requested.0.round(), requested.1.round());
    let (aw, ah) = (actual.0.round(), actual.1.round());
    if aw < rw || ah < rh {
        return Err(format!(
            "window client area is {aw}x{ah}, the scenario asks for {rw}x{rh}; the display is too small (or the window was resized)"
        ));
    }
    Ok(())
}

/// Builds the app for a scenario. With `dark`, the override is set before
/// any window exists, so the first frame is already dark.
fn init_scenario_app(cx: &mut App, setup: AppSetup, dark: bool) {
    fm_app::init_app(cx, setup);
    if dark {
        theme::set_override(Some(ThemeMode::Dark), cx);
    }
}

async fn drive(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    size: (f32, f32),
    steps: &'static [Step],
    clip: Option<&'static str>,
    target: &Path,
) -> Result<(), Failure> {
    cx.background_executor().timer(FIRST_FRAME).await;
    let scale = cx
        .update(|cx| window.update(cx, |_, w, _| w.scale_factor()))
        .map_err(|e| format!("window is gone: {e:#}"))?;
    #[expect(
        clippy::float_cmp,
        reason = "1.0 is exactly representable; this is a check for 100%"
    )]
    if scale != 1.0 {
        return Err("display scale is not 100%; screenshots are taken at 100%".into());
    }
    let (viewport, bounds) = cx
        .update(|cx| window.update(cx, |_, w, _| (w.viewport_size(), w.bounds())))
        .map_err(|e| format!("window is gone: {e:#}"))?;
    check_client_size(
        size,
        (f32::from(viewport.width), f32::from(viewport.height)),
    )?;
    check_cursor_outside(bounds)?;
    for step in steps {
        match step {
            Step::Wait(ms) => {
                cx.background_executor()
                    .timer(Duration::from_millis(*ms))
                    .await;
            }
            Step::WaitIdle => settle(cx, window).await?,
            Step::WaitFor(tag) => wait_for_tag(cx, window, tag, TAG_LIMIT).await?,
            Step::Click(tag) => {
                wait_for_tag(cx, window, tag, TAG_LIMIT).await?;
                cx.update(|cx| steps::apply(step, window, cx))?;
            }
            other => cx.update(|cx| steps::apply(other, window, cx))?,
        }
    }
    settle(cx, window).await?;
    if let Some(tag) = clip {
        wait_for_tag(cx, window, tag, TAG_LIMIT).await?;
    }
    let image = cx.update(|cx| capture(window, clip, cx))?;
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    }
    image
        .save(target)
        .map_err(|e| format!("could not write {}: {e}", target.display()))
}

/// Waits until [`IDLE_FRAMES`] frames have been presented in a row, each after
/// a short pause.
async fn settle(cx: &mut AsyncApp, window: AnyWindowHandle) -> Result<(), Failure> {
    for _ in 0..IDLE_FRAMES {
        cx.background_executor().timer(IDLE_PAUSE).await;
        next_frame(cx, window).await?;
    }
    Ok(())
}

/// Requests a frame and waits until it has been presented.
async fn next_frame(cx: &mut AsyncApp, window: AnyWindowHandle) -> Result<(), Failure> {
    request_frame(cx, window, false).await
}

/// Like [`next_frame`], and with `refresh` marks the window dirty so the frame
/// is drawn, not only presented.
async fn request_frame(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    refresh: bool,
) -> Result<(), Failure> {
    let presented = Rc::new(RefCell::new(false));
    let flag = presented.clone();
    cx.update(|cx| {
        window.update(cx, |_, w, _| {
            if refresh {
                w.refresh();
            }
            w.on_next_frame(move |_, _| *flag.borrow_mut() = true);
        })
    })
    .map_err(|e| format!("window is gone: {e:#}"))?;
    let mut waited = Duration::ZERO;
    while !*presented.borrow() {
        let step = Duration::from_millis(10);
        cx.background_executor().timer(step).await;
        waited += step;
        if waited >= WAIT_LIMIT {
            return Err(format!("wait timed out after {}s", WAIT_LIMIT.as_secs()));
        }
    }
    Ok(())
}

/// Runs forced frames until `tag` was drawn in the latest one and that frame
/// began after this call (`probe::frame` advanced), so a click never lands on
/// the coordinates of a state that was not drawn yet. Fails after `limit`.
async fn wait_for_tag(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    tag: &'static str,
    limit: Duration,
) -> Result<(), Failure> {
    let start = probe::frame();
    let mut waited = Duration::ZERO;
    loop {
        cx.background_executor().timer(IDLE_PAUSE).await;
        request_frame(cx, window, true).await?;
        waited += IDLE_PAUSE;
        if probe::frame() > start && probe::bounds(tag).is_some() {
            return Ok(());
        }
        if waited >= limit {
            return Err(format!("tag not found: {tag}"));
        }
    }
}

fn capture(
    window: AnyWindowHandle,
    clip: Option<&'static str>,
    cx: &mut App,
) -> Result<image::RgbaImage, Failure> {
    let (image, scale) = window
        .update(cx, |_, w, _| (w.render_to_image(), w.scale_factor()))
        .map_err(|e| format!("window is gone: {e:#}"))?;
    let image = image.map_err(|e| format!("capture failed: {e:#}"))?;
    match clip {
        None => Ok(image),
        Some(selector) => crop(&image, selector, scale),
    }
}

/// Crops `image` to the tagged element's bounds, scaled to device pixels.
fn crop(image: &image::RgbaImage, selector: &str, scale: f32) -> Result<image::RgbaImage, Failure> {
    let bounds =
        probe::bounds(selector).ok_or_else(|| format!("clip tag not found: {selector}"))?;
    let (x, y, w, h) = device_rect(bounds, scale, (image.width(), image.height()));
    if w == 0 || h == 0 {
        return Err(format!("clip tag {selector} has no area on screen"));
    }
    Ok(image::imageops::crop_imm(image, x, y, w, h).to_image())
}

/// `bounds` in device pixels, rounded to whole pixels and clamped to an image
/// of `limit` (width, height).
fn device_rect(bounds: Bounds<Pixels>, scale: f32, limit: (u32, u32)) -> (u32, u32, u32, u32) {
    let edge = |v: Pixels, max: u32| -> u32 {
        let device = (f32::from(v) * scale).round().max(0.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "non-negative and rounded; `as` saturates and `min` clamps to the image"
        )]
        let n = device as u32;
        n.min(max)
    };
    let x0 = edge(bounds.origin.x, limit.0);
    let y0 = edge(bounds.origin.y, limit.1);
    let x1 = edge(bounds.origin.x + bounds.size.width, limit.0);
    let y1 = edge(bounds.origin.y + bounds.size.height, limit.1);
    (x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0))
}

#[cfg(test)]
mod tests;
