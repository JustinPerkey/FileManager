use gpui::{bounds, point, px, size, AnyWindowHandle, TestAppContext};

use super::*;
use fm_app::app::shell::test_support::open;

fn sample() -> Scenario {
    scenarios()
        .into_iter()
        .find(|s| s.name == "pipeline-chosen")
        .expect("the pipeline-chosen scenario exists")
}

#[test]
fn scenario_names_are_unique_and_valid_file_stems() {
    let all = scenarios();
    assert!(!all.is_empty());
    let mut seen = std::collections::HashSet::new();
    for s in &all {
        assert!(!s.name.is_empty(), "empty scenario name");
        assert!(
            s.name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
            "{:?} is not a plain file stem",
            s.name
        );
        assert!(seen.insert(s.name), "duplicate scenario name {}", s.name);
        assert!(
            s.size.0 >= 800.0 && s.size.1 >= 560.0,
            "{} is below the minimum size",
            s.name
        );
    }
}

#[gpui::test]
fn steps_play_against_the_shell(cx: &mut TestAppContext) {
    let (shell, vcx) = open(cx, fm_app::tools::build);
    let handle = vcx.cx.windows()[0];
    for step in sample().steps {
        vcx.cx
            .update(|cx| steps::apply(step, handle, cx))
            .expect("step plays");
        vcx.run_until_parked();
    }
    assert_eq!(shell.read_with(vcx, |s, _| s.current()), ToolId::Pipeline);
}

#[gpui::test]
fn click_resolves_a_tag_and_hits_the_element(cx: &mut TestAppContext) {
    let (shell, vcx) = open(cx, fm_app::tools::build);
    let handle = vcx.cx.windows()[0];
    vcx.cx
        .update(|cx| steps::apply(&Step::Click("tool-nav-schedule"), handle, cx))
        .expect("the nav button is tagged");
    vcx.run_until_parked();
    assert_eq!(shell.read_with(vcx, |s, _| s.current()), ToolId::Schedule);
}

#[gpui::test]
fn missing_selector_fails_the_scenario(cx: &mut TestAppContext) {
    let (_, vcx) = open(cx, fm_app::tools::build);
    let handle = vcx.cx.windows()[0];
    let err = vcx
        .cx
        .update(|cx| steps::apply(&Step::Click("no-such-element"), handle, cx))
        .expect_err("an unknown selector fails");
    assert!(err.contains("no-such-element"), "{err}");
}

#[gpui::test]
fn click_on_stale_tag_fails_the_scenario(cx: &mut TestAppContext) {
    let (_, vcx) = open(cx, fm_app::tools::build);
    let handle = vcx.cx.windows()[0];
    assert!(probe::bounds("tool-nav-schedule").is_some());
    // A frame in which the element was not drawn.
    probe::begin_frame();
    let err = vcx
        .cx
        .update(|cx| steps::apply(&Step::Click("tool-nav-schedule"), handle, cx))
        .expect_err("a tag that was not drawn in the latest frame fails");
    assert!(err.contains("tag not found"), "{err}");
    assert!(err.contains("tool-nav-schedule"), "{err}");
    let image = image::RgbaImage::new(10, 10);
    let err = crop(&image, "tool-nav-schedule", 1.0).expect_err("clip fails too");
    assert!(err.contains("tag not found"), "{err}");
}

/// A view that draws the tag `late` only once `shown` is set.
struct Late {
    shown: std::rc::Rc<std::cell::Cell<bool>>,
    x: std::rc::Rc<std::cell::Cell<f32>>,
}

impl gpui::Render for Late {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use fm_ui::probe::Tag as _;
        use gpui::div;
        use gpui::prelude::*;
        probe::begin_frame();
        div().size_full().when(self.shown.get(), |d| {
            d.child(
                div()
                    .absolute()
                    .left(px(self.x.get()))
                    .w(px(30.0))
                    .h(px(20.0))
                    .tag("late"),
            )
        })
    }
}

type Cells = (
    std::rc::Rc<std::cell::Cell<bool>>,
    std::rc::Rc<std::cell::Cell<f32>>,
);

/// A window over `Late`, drawn once, with the cells that steer it.
fn open_late(
    cx: &mut TestAppContext,
    shown: bool,
) -> (Cells, AnyWindowHandle, &mut gpui::VisualTestContext) {
    use std::cell::Cell;
    use std::rc::Rc;

    let cells: Cells = (Rc::new(Cell::new(shown)), Rc::new(Cell::new(0.0)));
    let (view_shown, view_x) = cells.clone();
    let window = cx.add_window(move |_, _| Late {
        shown: view_shown,
        x: view_x,
    });
    let vcx = gpui::VisualTestContext::from_window(window.into(), cx).into_mut();
    vcx.run_until_parked();
    (cells, window.into(), vcx)
}

type Outcome = std::rc::Rc<std::cell::RefCell<Option<Result<(), Failure>>>>;

/// Spawns `wait_for_tag("late", ..)` and polls it once, before any frame.
fn spawn_wait(vcx: &mut gpui::VisualTestContext, handle: AnyWindowHandle) -> Outcome {
    let outcome: Outcome = Outcome::default();
    let slot = outcome.clone();
    vcx.cx
        .spawn(async move |mut acx| {
            let result = wait_for_tag(&mut acx, handle, "late", TAG_LIMIT).await;
            *slot.borrow_mut() = Some(result);
        })
        .detach();
    vcx.run_until_parked();
    outcome
}

/// One tick: the simulated clock moves 10 ms and the frame the wait asked for
/// is delivered (tests have no frame loop).
fn tick(vcx: &mut gpui::VisualTestContext) {
    vcx.cx.executor().advance_clock(Duration::from_millis(10));
    vcx.update(|window, cx| {
        window.refresh();
        window.simulate_next_frame(cx);
    });
    vcx.run_until_parked();
}

/// Ticks until the wait ends; returns its result and the ticks taken.
fn finish(vcx: &mut gpui::VisualTestContext, outcome: &Outcome) -> (Result<(), Failure>, usize) {
    let mut ticks = 0;
    while outcome.borrow().is_none() {
        assert!(ticks < 1000, "the wait never ended");
        tick(vcx);
        ticks += 1;
    }
    let result = outcome.borrow_mut().take().expect("finished");
    (result, ticks)
}

/// Plays `wait_for_tag("late", ..)` on a window whose `late` tag appears after
/// `appear_after` ticks (never, with `None`). Returns the outcome and the
/// ticks it took; the clock is simulated, one tick is one frame pause.
fn wait_late(cx: &mut TestAppContext, appear_after: Option<usize>) -> (Result<(), Failure>, usize) {
    let ((shown, _), handle, vcx) = open_late(cx, false);
    assert!(probe::bounds("late").is_none());
    let outcome = spawn_wait(vcx, handle);
    let mut ticks = 0;
    while outcome.borrow().is_none() {
        assert!(ticks < 1000, "the wait never ended");
        if Some(ticks) == appear_after {
            shown.set(true);
        }
        tick(vcx);
        ticks += 1;
    }
    let result = outcome.borrow_mut().take().expect("finished");
    (result, ticks)
}

#[gpui::test]
fn a_click_waits_for_a_tag_that_appears_after_a_few_frames(cx: &mut TestAppContext) {
    let (result, ticks) = wait_late(cx, Some(20));
    assert_eq!(result, Ok(()));
    assert!(ticks >= 20, "it returned before the tag was drawn");
}

#[gpui::test]
fn a_tag_that_never_appears_fails_after_the_limit(cx: &mut TestAppContext) {
    let (result, ticks) = wait_late(cx, None);
    assert_eq!(result, Err("tag not found: late".to_string()));
    // 5 s of simulated time at 10 ms a tick, give or take the frame pauses.
    assert!(ticks >= 100, "gave up after {ticks} ticks");
}

#[gpui::test]
fn a_wait_ignores_a_tag_from_the_frame_before_it(cx: &mut TestAppContext) {
    let ((shown, _), handle, vcx) = open_late(cx, true);
    assert!(probe::bounds("late").is_some());
    // A model change no frame has shown.
    shown.set(false);
    let outcome = spawn_wait(vcx, handle);
    assert!(outcome.borrow().is_none(), "answered from the old frame");
    let (result, _) = finish(vcx, &outcome);
    assert_eq!(result, Err("tag not found: late".to_string()));
}

#[gpui::test]
fn a_wait_for_a_drawn_tag_returns_after_a_fresh_frame(cx: &mut TestAppContext) {
    let (_, handle, vcx) = open_late(cx, true);
    let before = probe::frame();
    let outcome = spawn_wait(vcx, handle);
    assert!(outcome.borrow().is_none(), "returned before a fresh frame");
    let (result, ticks) = finish(vcx, &outcome);
    assert_eq!(result, Ok(()));
    assert!(ticks >= 1);
    assert!(probe::frame() > before);
}

#[gpui::test]
fn a_wait_resolves_a_moved_tag_where_the_latest_state_draws_it(cx: &mut TestAppContext) {
    let ((_, x), handle, vcx) = open_late(cx, true);
    assert_eq!(probe::bounds("late").expect("drawn").origin.x, px(0.0));
    x.set(200.0);
    let outcome = spawn_wait(vcx, handle);
    let (result, _) = finish(vcx, &outcome);
    assert_eq!(result, Ok(()));
    assert_eq!(probe::bounds("late").expect("drawn").origin.x, px(200.0));
}

#[gpui::test]
fn the_test_player_ignores_a_tag_from_the_frame_before_it(cx: &mut TestAppContext) {
    let ((shown, _), _, vcx) = open_late(cx, true);
    assert!(probe::bounds("late").is_some());
    shown.set(false);
    let result = steps::test_player::wait_for_tag(vcx, "late", Duration::from_millis(200));
    assert_eq!(result, Err("tag not found: late".to_string()));
}

#[test]
fn every_tool_after_the_first_waits_for_its_view() {
    // The player draws no frame between steps that are not waits, and a tool
    // other than the first loads on a worker thread: its first step is
    // `WaitFor(tag)`, which `Drop`, `DragEnter` and `Watcher` rely on.
    for s in scenarios() {
        for (i, step) in s.steps.iter().enumerate() {
            if let Step::SelectTool(id) = step {
                if *id != ToolId::ALL[0] {
                    assert!(
                        matches!(s.steps.get(i + 1), Some(Step::WaitFor(_))),
                        "{}: SelectTool is not followed by WaitFor",
                        s.name
                    );
                }
            }
        }
    }
}

#[test]
fn clip_rect_is_in_device_pixels_and_clamped() {
    let b = bounds(point(px(10.0), px(20.0)), size(px(30.0), px(40.0)));
    assert_eq!(device_rect(b, 1.0, (1000, 700)), (10, 20, 30, 40));
    assert_eq!(device_rect(b, 1.25, (1000, 700)), (13, 25, 37, 50));
    let off = bounds(point(px(990.0), px(690.0)), size(px(30.0), px(40.0)));
    assert_eq!(device_rect(off, 1.0, (1000, 700)), (990, 690, 10, 10));
}

#[test]
fn crop_fails_for_an_unknown_selector() {
    let image = image::RgbaImage::new(10, 10);
    let err = crop(&image, "no-such-element", 1.0).expect_err("unknown selector");
    assert!(err.contains("no-such-element"), "{err}");
}

fn args(list: &[&str]) -> Result<cli::Args, String> {
    cli::parse(list.iter().map(|s| (*s).to_owned()))
}

#[test]
fn parse_out_is_required() {
    assert!(args(&[]).expect_err("no --out").contains("--out"));
    assert!(args(&["--dark"]).is_err());
    assert_eq!(
        args(&["--out", "shots"]).expect("parses").out,
        PathBuf::from("shots")
    );
}

#[test]
fn parse_only_splits_on_commas() {
    let a = args(&["--out", "o", "--only", "a,b-c,d"]).expect("parses");
    assert_eq!(a.only, Some(vec!["a".into(), "b-c".into(), "d".into()]));
    assert_eq!(args(&["--out", "o"]).expect("parses").only, None);
}

#[test]
fn parse_prefix_and_dark() {
    let a = args(&["--out", "o", "--prefix", "p-", "--dark"]).expect("parses");
    assert_eq!(a.prefix, "p-");
    assert!(a.dark);
    let a = args(&["--out", "o"]).expect("parses");
    assert_eq!(a.prefix, "");
    assert!(!a.dark);
}

#[test]
fn parse_rejects_unknown_flag() {
    let err = args(&["--out", "o", "--bogus"]).expect_err("unknown");
    assert!(err.contains("--bogus"), "{err}");
}

#[test]
fn parse_rejects_missing_value() {
    for flag in [
        "--out",
        "--only",
        "--prefix",
        "--child",
        "--child-timeout-ms",
    ] {
        let err = args(&[flag]).expect_err("needs a value");
        assert!(err.contains(flag), "{err}");
    }
    assert!(args(&["--out", "o", "--child-timeout-ms", "soon"]).is_err());
}

#[test]
fn child_timeout_is_reported() {
    let started = std::time::Instant::now();
    let (failed, lines) =
        cli::run_children(&["hangs", "quick"], Duration::from_millis(200), |name| {
            let mut cmd;
            if name == "hangs" {
                #[cfg(unix)]
                {
                    cmd = std::process::Command::new("sleep");
                    cmd.arg("30");
                }
                #[cfg(windows)]
                {
                    cmd = std::process::Command::new("ping");
                    cmd.args(["-n", "30", "127.0.0.1"]);
                }
            } else {
                #[cfg(unix)]
                {
                    cmd = std::process::Command::new("true");
                }
                #[cfg(windows)]
                {
                    cmd = std::process::Command::new("cmd");
                    cmd.args(["/C", "exit 0"]);
                }
            }
            cmd
        });
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the hang was not killed"
    );
    assert!(failed);
    // The hang is reported with the name; the next scenario still ran.
    assert_eq!(
        lines,
        vec!["FAIL hangs: timed out after 200 ms".to_string()]
    );
}

fn is_dark(cx: &TestAppContext) -> bool {
    use gpui_component::ActiveTheme;
    cx.read(|cx| cx.theme().is_dark())
}

#[gpui::test]
fn dark_flag_sets_override_before_first_frame(cx: &mut TestAppContext) {
    let mut setup = AppSetup::for_tests();
    (sample().setup)(&mut setup);
    cx.update(|cx| init_scenario_app(cx, setup, true));
    // Dark before any window exists, and still dark once the first one opens
    // and reads the (light) system appearance.
    assert!(is_dark(cx));
    let opening = cx.update(|cx| fm_app::open_main_window(cx, (1000.0, 700.0)));
    cx.foreground_executor()
        .block_test(opening)
        .expect("window opens");
    assert!(is_dark(cx));
}

#[gpui::test]
fn without_the_dark_flag_the_theme_follows_the_system(cx: &mut TestAppContext) {
    let setup = AppSetup::for_tests();
    cx.update(|cx| init_scenario_app(cx, setup, false));
    let opening = cx.update(|cx| fm_app::open_main_window(cx, (1000.0, 700.0)));
    cx.foreground_executor()
        .block_test(opening)
        .expect("window opens");
    assert!(!is_dark(cx));
}

const MANUAL: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/manual/user-manual.md"
));

/// The stems of every `images/<name>.png` the manual references.
fn manual_images() -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    let mut rest = MANUAL;
    while let Some(at) = rest.find("images/") {
        rest = &rest[at + "images/".len()..];
        let stem: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if rest[stem.len()..].starts_with(".png") {
            found.insert(stem);
        }
    }
    found
}

#[test]
fn every_manual_image_has_a_scenario() {
    let images = manual_images();
    assert!(!images.is_empty(), "the manual references no images");
    let known: Vec<&str> = scenarios().iter().map(|s| s.name).collect();
    let missing: Vec<&String> = images
        .iter()
        .filter(|n| !known.contains(&n.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "manual images without a scenario: {missing:?}"
    );
}

#[test]
fn no_orphan_manual_images() {
    let images = manual_images();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/manual/images");
    let orphans: Vec<String> = std::fs::read_dir(&dir)
        .expect("the manual's image folder")
        .filter_map(|e| {
            let path = e.expect("an entry").path();
            (path.extension().is_some_and(|x| x == "png")).then(|| {
                path.file_stem()
                    .expect("a stem")
                    .to_string_lossy()
                    .into_owned()
            })
        })
        .filter(|stem| !images.contains(stem))
        .collect();
    assert!(
        orphans.is_empty(),
        "images the manual does not use: {orphans:?}"
    );
}

#[test]
fn compare_writes_side_by_side() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (old, new, out) = (
        dir.path().join("old"),
        dir.path().join("new"),
        dir.path().join("out"),
    );
    std::fs::create_dir_all(&old).expect("old dir");
    std::fs::create_dir_all(&new).expect("new dir");
    image::RgbaImage::new(4, 3)
        .save(old.join("a.png"))
        .expect("old a");
    image::RgbaImage::new(5, 2)
        .save(new.join("a.png"))
        .expect("new a");
    image::RgbaImage::new(2, 2)
        .save(new.join("b.png"))
        .expect("new b");
    std::fs::write(new.join("notes.txt"), "not an image").expect("other file");

    let report = compare::compare(&old, &new, &out).expect("compares");
    assert!(!report.failed, "{:?}", report.lines);
    assert_eq!(
        image::image_dimensions(out.join("a.png")).expect("a PNG"),
        (4 + 5 + 48, 3 + 32)
    );
    assert_eq!(
        image::image_dimensions(out.join("b.png")).expect("a PNG"),
        (2 + 48, 2 + 32)
    );
    assert!(!out.join("notes.txt").exists());
    assert_eq!(report.lines.len(), 2);

    std::fs::write(new.join("a.png"), "broken").expect("corrupt");
    let report = compare::compare(&old, &new, &out).expect("compares");
    assert!(report.failed);
}

#[cfg(windows)]
mod capture {
    use super::*;

    fn scenario(
        name: &'static str,
        clip: Option<&'static str>,
        steps: &'static [Step],
    ) -> Scenario {
        Scenario {
            name,
            size: (1000.0, 700.0),
            setup: |_| {},
            steps,
            clip,
        }
    }

    /// The sample scenario's size in pixels at 100% scale.
    fn sample_pixels() -> (u32, u32) {
        let (w, h) = sample().size;
        (pixels(w), pixels(h))
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "scenario sizes are small positive whole numbers"
    )]
    fn pixels(v: f32) -> u32 {
        v.round() as u32
    }

    #[test]
    fn capture_writes_png() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = run_scenario(&sample(), dir.path(), "t-", false).expect("sample renders");
        assert_eq!(path, dir.path().join("t-pipeline-chosen.png"));
        let (w, h) = image::image_dimensions(&path).expect("a PNG");
        assert_eq!((w, h), sample_pixels());
    }

    #[test]
    fn dark_run_writes_png() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = run_scenario(&sample(), dir.path(), "dark-", true).expect("renders dark");
        assert_eq!(path, dir.path().join("dark-pipeline-chosen.png"));
        assert_eq!(
            image::image_dimensions(&path).expect("a PNG"),
            sample_pixels()
        );
    }

    #[test]
    fn clip_crops_to_element_bounds() {
        let dir = tempfile::tempdir().expect("temp dir");
        let s = scenario("clip", Some("tool-nav-pipeline"), &[Step::WaitIdle]);
        let path = run_scenario(&s, dir.path(), "", false).expect("renders");
        let b = probe::bounds("tool-nav-pipeline").expect("tagged");
        let (_, _, w, h) = device_rect(b, 1.0, (1000, 700));
        assert_eq!(image::image_dimensions(&path).expect("a PNG"), (w, h));
    }

    #[test]
    fn unknown_clip_fails_the_scenario() {
        let dir = tempfile::tempdir().expect("temp dir");
        let s = scenario("bad-clip", Some("no-such-element"), &[]);
        let err = run_scenario(&s, dir.path(), "", false).expect_err("fails");
        assert!(err.contains("no-such-element"), "{err}");
        assert!(!dir.path().join("bad-clip.png").exists());
    }

    #[test]
    fn missing_click_selector_fails_the_run() {
        let dir = tempfile::tempdir().expect("temp dir");
        let s = scenario("bad-click", None, &[Step::Click("no-such-element")]);
        let err = run_scenario(&s, dir.path(), "", false).expect_err("fails");
        assert!(err.contains("no-such-element"), "{err}");
    }
}

#[test]
fn client_size_smaller_fails() {
    let e = check_client_size((1366.0, 800.0), (1024.0, 720.0)).expect_err("smaller");
    assert!(e.contains("1024x720") && e.contains("1366x800"), "{e}");
    assert!(check_client_size((1366.0, 800.0), (1366.0, 720.0)).is_err());
    assert!(check_client_size((1366.0, 800.0), (1024.0, 800.0)).is_err());
}

#[test]
fn client_size_exact_or_larger_passes() {
    assert!(check_client_size((1366.0, 800.0), (1366.0, 800.0)).is_ok());
    assert!(check_client_size((1366.0, 800.0), (1366.4, 800.0)).is_ok());
    assert!(check_client_size((1000.0, 700.0), (1366.0, 800.0)).is_ok());
}

#[test]
fn park_point_avoids_the_window() {
    use cursor::{park_point, window_rect, Rect};
    let screen = Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    let avoid = window_rect(screen, (1366.0, 800.0));
    assert_eq!((avoid.width, avoid.height), (1366 + 128, 800 + 128));
    let point = park_point(screen, avoid).expect("a corner is free");
    assert_eq!(point, (1, 1));
    assert!(!avoid.contains(point));
    // A window covering the whole screen leaves nowhere to park.
    assert_eq!(park_point(screen, screen), None);
    // A window touching the top-left corner: the next free corner.
    let corner = Rect {
        x: 0,
        y: 0,
        width: 500,
        height: 500,
    };
    assert_eq!(park_point(screen, corner), Some((1918, 1)));
}
