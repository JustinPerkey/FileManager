//! View tests of the Pipeline screen: wiring to the model, not pixels. Each
//! runs in a headless window under `Root` over a fixture backend and the fake
//! platform.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use fm_pipeline::session::{Finished, PipelineError, PipelineSession, StepId};
use gpui::{px, size, AppContext as _, Entity, Modifiers, TestAppContext, VisualTestContext};
use gpui_component::{Root, ThemeMode};

use super::PipelineView;
use crate::tools::pipeline::backend::{PipelineBackend, StepJob};
use crate::tools::pipeline::fixtures::{Behavior, FixturePipeline, PipelineFixture, StepGate};
use crate::tools::pipeline::model::{Pending, PipelineModel, StepStatus};
use crate::tools::pipeline::text;
use fm_ui::jobs::{WorkerGate, WorkerGateHandle};
use fm_ui::platform::fake::{FakePlatform, PlatformCall};
use fm_ui::platform::{self, OpenError, PickError};

struct Screen {
    model: Entity<PipelineModel>,
    view: Entity<PipelineView>,
    fake: FakePlatform,
}

fn open(
    cx: &mut TestAppContext,
    backend: impl PipelineBackend,
) -> (Screen, &mut VisualTestContext) {
    open_with(cx, backend, false).0
}

/// `gated`: the worker gate is closed, so the model is still loading; the
/// handle opens it.
fn open_with(
    cx: &mut TestAppContext,
    backend: impl PipelineBackend,
    gated: bool,
) -> ((Screen, &mut VisualTestContext), Option<WorkerGateHandle>) {
    // Step jobs run on real threads.
    cx.executor().allow_parking();
    let fake = FakePlatform::new();
    let installed = fake.clone();
    cx.update(|cx| {
        gpui_component::init(cx);
        fm_ui::theme::apply(ThemeMode::Light, cx);
        platform::set_platform(cx, installed);
    });
    let handle = gated.then(|| cx.update(WorkerGate::install_closed));
    let made: std::rc::Rc<std::cell::RefCell<Option<_>>> = std::rc::Rc::default();
    let out = made.clone();
    let (_root, vcx) = cx.add_window_view(move |window, cx| {
        let model = cx.new(|cx| PipelineModel::new(Box::new(backend), cx));
        let view = cx.new(|cx| PipelineView::new(model.clone(), window, cx));
        *out.borrow_mut() = Some((model, view.clone()));
        Root::new(view, window, cx)
    });
    vcx.simulate_resize(size(px(1000.0), px(800.0)));
    // Focus-out and blur events only fire in an active window.
    vcx.update(|window, _| window.activate_window());
    vcx.run_until_parked();
    let (model, view) = made.borrow_mut().take().expect("view created");
    let screen = Screen { model, view, fake };
    if !gated {
        idle(vcx, &screen);
    }
    ((screen, vcx), handle)
}

/// Runs until nothing loads and no step runs.
fn idle(cx: &mut VisualTestContext, s: &Screen) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.run_until_parked();
        if s.model.read_with(cx, |m, _| !m.busy() && !m.loading()) {
            cx.run_until_parked();
            return;
        }
        assert!(Instant::now() < deadline, "never idle");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Waits until `done` holds, running the executor.
fn until(cx: &mut VisualTestContext, s: &Screen, done: impl Fn(&PipelineModel) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.run_until_parked();
        if s.model.read_with(cx, |m, _| done(m)) {
            return;
        }
        assert!(Instant::now() < deadline, "condition never held");
        std::thread::sleep(Duration::from_millis(2));
    }
}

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

fn has(cx: &mut VisualTestContext, name: &'static str) -> bool {
    cx.debug_bounds(name).is_some()
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = cx
        .debug_bounds(name)
        .unwrap_or_else(|| panic!("no element {name}"))
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn field(s: &Screen, cx: &mut VisualTestContext) -> String {
    let input = s.view.read_with(cx, |v, _| v.input.clone());
    input.read_with(cx, |i, _| i.value().to_string())
}

fn focus_field(s: &Screen, cx: &mut VisualTestContext) {
    let input = s.view.read_with(cx, |v, _| v.input.clone());
    cx.update(|window, cx| input.update(cx, |i, cx| i.focus(window, cx)));
    cx.run_until_parked();
}

fn folder(s: &Screen, cx: &mut VisualTestContext) -> Option<String> {
    s.model.read_with(cx, |m, _| {
        m.session()
            .and_then(|x| x.directory.as_ref())
            .map(|d| d.path.clone())
    })
}

fn status(s: &Screen, cx: &mut VisualTestContext, id: StepId) -> StepStatus {
    s.model.read_with(cx, |m, _| m.step_status(id))
}

fn row_focused(s: &Screen, cx: &mut VisualTestContext, i: usize) -> bool {
    let handle = s.view.read_with(cx, |v, _| v.rows[i].clone());
    cx.update(|window, _| handle.is_focused(window))
}

fn next_focused(s: &Screen, cx: &mut VisualTestContext) -> bool {
    let handle = s.view.read_with(cx, |v, _| v.run_next.clone());
    cx.update(|window, _| handle.is_focused(window))
}

/// A tag name built at run time (test code: leaking it is fine).
fn tag(prefix: &str, n: usize) -> &'static str {
    Box::leak(format!("{prefix}-{n}").into_boxed_str())
}

/// Every tag a drawn screen has: the fixed ones, then one step row and one
/// Run button per step.
fn all_tags() -> Vec<&'static str> {
    let mut tags = vec![
        "pipeline-folder-input",
        "pipeline-browse",
        "pipeline-run-next",
        "pipeline-run-all",
    ];
    for n in 1..=text::STEP_IDS.len() {
        tags.push(tag("pipeline-step", n));
        tags.push(tag("pipeline-run", n));
    }
    tags
}

fn assert_screen(cx: &mut VisualTestContext, what: &str) {
    for name in all_tags() {
        assert!(has(cx, name), "{what}: no {name}");
    }
}

#[gpui::test]
fn renders_each_fixture_state(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::empty());
    assert_screen(cx, "empty");
    assert!(!has(cx, "pipeline-folder-note"), "no folder, no note");
    assert!(!has(cx, "pipeline-error"));
    assert_eq!(
        s.model.read_with(cx, |m, _| m.run_reason()),
        Some(text::REASON_NO_FOLDER)
    );

    let (s, cx) = open(cx, FixturePipeline::chosen());
    assert_screen(cx, "chosen");
    assert!(has(cx, "pipeline-folder-note"), "the subfolder count");
    assert!(!has(cx, "pipeline-field-error"));
    assert_eq!(field(&s, cx), "C:\\Deliveries\\2026-10");

    let (s, cx) = open(cx, FixturePipeline::bad());
    assert_screen(cx, "bad");
    assert!(has(cx, "pipeline-field-error"), "the folder's error line");
    assert!(!has(cx, "pipeline-folder-note"));
    assert_eq!(
        field(&s, cx),
        "C:\\Deliveries\\2026-13",
        "the typed path stays"
    );

    let (s, cx) = open(cx, FixturePipeline::ran());
    assert_screen(cx, "ran");
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::NotImplemented);

    let (s, cx) = open(cx, FixturePipeline::demo());
    assert_screen(cx, "demo");
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::Passed);
    assert_eq!(status(&s, cx, StepId::RunBatch), StepStatus::Problems(2));
    assert_eq!(text::status_label(StepStatus::Problems(2)), "2 problems");
    assert!(has(cx, "pipeline-issues-2"), "the problems list");
    assert!(!has(cx, "pipeline-issues-1"));
}

#[gpui::test]
fn per_step_state_matches_step_ids(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen());
    s.view.read_with(cx, |v, _| {
        assert_eq!(v.rows.len(), text::STEP_IDS.len());
        assert_eq!(v.details.len(), text::STEP_IDS.len());
    });
}

#[gpui::test]
fn slow_fixture_shows_a_step_running(cx: &mut TestAppContext) {
    let gate = StepGate::new();
    let backend = FixturePipeline::chosen().with_gate(&gate, Duration::from_secs(20));
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-next");
    until(cx, &s, |m| m.running() == Some(StepId::Verify));
    assert_screen(cx, "running");
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::Running);
    assert!(s.model.read_with(cx, |m, _| m.via_next().is_some()));
    // The folder field and Run next are inert; a second click runs nothing.
    click(cx, "pipeline-run-all");
    assert!(s.model.read_with(cx, |m, _| m.pending().is_none()));
    gate.open();
    idle(cx, &s);
}

#[gpui::test]
fn step_list_shows_lock_lines_and_note(cx: &mut TestAppContext) {
    let (_s, cx) = open(cx, FixturePipeline::chosen());
    assert!(
        !has(cx, "pipeline-lock-1"),
        "the first step is never locked"
    );
    for n in 2..=text::STEP_IDS.len() {
        let name = tag("pipeline-lock", n);
        assert!(has(cx, name), "{name}");
    }
    assert_eq!(
        text::runs_after(StepId::Verify),
        "Runs after Check required files passes."
    );
    assert!(has(cx, "pipeline-folder-note"));
    // Once the first step passes, the second unlocks.
    let (_s, cx) = open(cx, FixturePipeline::demo());
    assert!(!has(cx, "pipeline-lock-2"));
    assert!(has(cx, "pipeline-lock-3"));
}

#[gpui::test]
fn failed_step_shows_details(cx: &mut TestAppContext) {
    let backend =
        FixturePipeline::chosen().with_behavior(StepId::Verify, Behavior::Fail("disk gone".into()));
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::Failed);
    assert!(has(cx, "pipeline-details-1"));
    assert!(!s.view.read_with(cx, |v, _| v.details[0]));
    click(cx, "pipeline-details-1");
    assert!(s.view.read_with(cx, |v, _| v.details[0]));
}

#[gpui::test]
fn enter_commits_typed_folder(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::empty());
    focus_field(&s, cx);
    cx.simulate_input("C:\\Typed\\Jobs");
    assert_eq!(folder(&s, cx), None, "nothing is sent while typing");
    press(cx, "enter");
    idle(cx, &s);
    assert_eq!(folder(&s, cx).as_deref(), Some("C:\\Typed\\Jobs"));
    assert!(has(cx, "pipeline-folder-note"));
}

#[gpui::test]
fn blur_commits_and_escape_reverts(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen());
    focus_field(&s, cx);
    cx.update(|window, cx| {
        let input = s.view.read(cx).input.clone();
        input.update(cx, |i, cx| i.set_value("C:\\Other", window, cx));
    });
    press(cx, "escape");
    assert_eq!(
        field(&s, cx),
        "C:\\Deliveries\\2026-10",
        "Escape drops the draft"
    );
    assert_eq!(folder(&s, cx).as_deref(), Some("C:\\Deliveries\\2026-10"));

    focus_field(&s, cx);
    cx.simulate_input("2");
    assert_eq!(
        field(&s, cx),
        "C:\\Deliveries\\2026-102",
        "typing is a draft"
    );
    assert_eq!(folder(&s, cx).as_deref(), Some("C:\\Deliveries\\2026-10"));
    // Leaving the field commits.
    press(cx, "tab");
    idle(cx, &s);
    assert_eq!(folder(&s, cx).as_deref(), Some("C:\\Deliveries\\2026-102"));
    assert_eq!(field(&s, cx), "C:\\Deliveries\\2026-102");
}

#[gpui::test]
fn browse_button_calls_platform_pick(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::empty());
    s.fake.answer_pick(Ok(Some(PathBuf::from("C:\\Picked"))));
    click(cx, "pipeline-browse");
    idle(cx, &s);
    let picks = s
        .fake
        .calls()
        .into_iter()
        .filter(|c| matches!(c, PlatformCall::Pick(_)))
        .count();
    assert_eq!(picks, 1);
    assert_eq!(folder(&s, cx).as_deref(), Some("C:\\Picked"));
    assert_eq!(field(&s, cx), "C:\\Picked", "the field follows the session");
}

#[gpui::test]
fn run_next_click_and_keyboard_run_step(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen().all_pass());
    click(cx, "pipeline-run-next");
    idle(cx, &s);
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::Passed);
    // Focus came back to Run next; Enter on it asks for the next step, which
    // confirms first.
    assert!(next_focused(&s, cx), "focus returns to Run next");
    press(cx, "enter");
    let pending = s.model.read_with(cx, |m, _| m.pending().map(|(p, _)| *p));
    assert_eq!(
        pending,
        Some(Pending::Step {
            id: StepId::RunBatch,
            via_next: true
        })
    );
    press(cx, "escape");
    // A step's own button runs that step on a click.
    click(cx, "pipeline-run-2");
    assert!(s.model.read_with(cx, |m, _| m.pending().is_some()));
}

#[gpui::test]
fn confirming_step_opens_dialog_and_cancel_runs_nothing(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen().all_pass());
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    click(cx, "pipeline-run-2");
    assert!(has(cx, "dialog-cancel"), "the confirmation is open");
    assert!(has(cx, "dialog-confirm"));
    assert!(has(cx, "pipeline-confirm-folder"), "the folder line");
    // Focus starts on Cancel: Enter cancels.
    press(cx, "enter");
    assert!(s.model.read_with(cx, |m, _| m.pending().is_none()));
    assert!(!has(cx, "dialog-cancel"), "closed");
    assert_ne!(status(&s, cx, StepId::RunBatch), StepStatus::Passed);

    click(cx, "pipeline-run-2");
    press(cx, "escape");
    assert!(!has(cx, "dialog-cancel"));
    assert_ne!(status(&s, cx, StepId::RunBatch), StepStatus::Passed);

    click(cx, "pipeline-run-2");
    click(cx, "dialog-confirm");
    idle(cx, &s);
    assert_eq!(status(&s, cx, StepId::RunBatch), StepStatus::Passed);
    assert!(!has(cx, "dialog-confirm"));
    assert!(row_focused(&s, cx, 1), "focus follows the confirmed step");
}

#[gpui::test]
fn keyboard_confirm_moves_focus_to_the_step_row(cx: &mut TestAppContext) {
    let backend = FixturePipeline::chosen()
        .all_pass()
        .with_delay(Duration::from_millis(300));
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    // Focus nowhere, then the confirmation opens and takes it.
    cx.update(gpui::Window::blur);
    cx.run_until_parked();
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
    s.model.update(cx, PipelineModel::request_next);
    cx.run_until_parked();
    assert!(has(cx, "dialog-confirm"));
    press(cx, "tab");
    press(cx, "enter");
    until(cx, &s, |m| m.running() == Some(StepId::RunBatch));
    assert!(row_focused(&s, cx, 1), "the confirmed step's row has focus");
    idle(cx, &s);
}

#[gpui::test]
fn keyboard_confirm_moves_focus_to_the_step_row_with_reduced_motion(cx: &mut TestAppContext) {
    let backend = FixturePipeline::chosen()
        .all_pass()
        .with_delay(Duration::from_millis(300));
    let (s, cx) = open(cx, backend);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    // Focus nowhere, then the confirmation opens and takes it.
    cx.update(gpui::Window::blur);
    cx.run_until_parked();
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
    s.model.update(cx, PipelineModel::request_next);
    cx.run_until_parked();
    assert!(has(cx, "dialog-confirm"));
    press(cx, "tab");
    press(cx, "enter");
    until(cx, &s, |m| m.running() == Some(StepId::RunBatch));
    assert!(row_focused(&s, cx, 1), "the confirmed step's row has focus");
    idle(cx, &s);
}

#[gpui::test]
fn queued_focus_applies_when_nothing_is_focused(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen());
    cx.update(gpui::Window::blur);
    cx.run_until_parked();
    s.view.update(cx, |v, cx| {
        v.focus = Some(super::Target::RunNext);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(next_focused(&s, cx), "focus nowhere: the move applies");
}

#[gpui::test]
fn long_subfolder_name_stays_inside_its_cell(cx: &mut TestAppContext) {
    let backend = FixturePipeline::chosen().with_behavior(
        StepId::Verify,
        Behavior::Problems(
            "Problems found.".into(),
            vec![(Some("x".repeat(200)), "missing file".into())],
        ),
    );
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    let page = cx.debug_bounds("pipeline-page").expect("page");
    let window = cx.update(|w, _| w.viewport_size().width);
    assert!(page.right() <= window, "page inside the window");
    for name in ["pipeline-issues-1", "pipeline-step-1"] {
        let b = cx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}"));
        assert!(b.right() <= page.right(), "{name} ends at {:?}", b.right());
    }
}

#[gpui::test]
fn run_buttons_disabled_with_reason(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::empty());
    click(cx, "pipeline-run-next");
    click(cx, "pipeline-run-all");
    click(cx, "pipeline-run-1");
    assert!(s
        .model
        .read_with(cx, |m, _| m.pending().is_none() && !m.busy()));
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::NotRun);

    let (s, cx) = open(cx, FixturePipeline::bad());
    click(cx, "pipeline-run-1");
    assert!(s.model.read_with(cx, |m, _| !m.busy()));
    assert_eq!(
        s.model.read_with(cx, |m, _| m.run_reason()),
        Some(text::REASON_BAD_FOLDER)
    );

    // A locked step does nothing even with a folder.
    let (s, cx) = open(cx, FixturePipeline::chosen());
    click(cx, "pipeline-run-3");
    assert!(s
        .model
        .read_with(cx, |m, _| m.pending().is_none() && !m.busy()));
}

#[gpui::test]
fn error_banner_reshows_on_new_generation(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::empty());
    assert!(!has(cx, "pipeline-error"));
    let fail = |s: &Screen| {
        s.fake.answer_pick(Err(PickError::Failed {
            detail: "no shell".into(),
        }));
    };
    fail(&s);
    click(cx, "pipeline-browse");
    idle(cx, &s);
    assert!(has(cx, "pipeline-error"));
    let first = s.model.read_with(cx, |m, _| m.error_generation());
    click(cx, "banner-dismiss");
    assert!(!has(cx, "pipeline-error"), "dismissed");

    fail(&s);
    click(cx, "pipeline-browse");
    idle(cx, &s);
    assert!(has(cx, "pipeline-error"), "the same error shows again");
    assert!(s.model.read_with(cx, |m, _| m.error_generation()) > first);
}

/// Panics on its first `session` call, so the first load fails.
struct FailsFirstLoad {
    inner: FixturePipeline,
    failed: Arc<AtomicBool>,
}

impl PipelineBackend for FailsFirstLoad {
    fn session(&mut self) -> PipelineSession {
        assert!(self.failed.swap(true, Ordering::SeqCst), "first load fails");
        self.inner.session()
    }
    fn set_directory(&mut self, path: Option<PathBuf>) -> Result<PipelineSession, PipelineError> {
        self.inner.set_directory(path)
    }
    fn begin_step(
        &mut self,
        step: StepId,
        expected: &str,
    ) -> Result<Box<dyn StepJob>, PipelineError> {
        self.inner.begin_step(step, expected)
    }
    fn finish_step(&mut self, step: StepId, finished: Finished) -> PipelineSession {
        self.inner.finish_step(step, finished)
    }
}

#[gpui::test]
fn retry_after_load_failure(cx: &mut TestAppContext) {
    let backend = FailsFirstLoad {
        inner: FixturePipeline::chosen(),
        failed: Arc::default(),
    };
    let (s, cx) = open(cx, backend);
    assert!(s.model.read_with(cx, |m, _| m.load_failed()));
    assert!(has(cx, "pipeline-error"));
    assert!(has(cx, "pipeline-retry"));
    assert!(!has(cx, "pipeline-folder-input"), "nothing else renders");
    assert!(!has(cx, "pipeline-run-next"));
    click(cx, "pipeline-retry");
    idle(cx, &s);
    assert!(!has(cx, "pipeline-retry"));
    assert!(has(cx, "pipeline-folder-input"));
    assert_eq!(folder(&s, cx).as_deref(), Some("C:\\Deliveries\\2026-10"));
}

#[gpui::test]
fn focus_follows_hint_after_run_next(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen().all_pass());
    click(cx, "pipeline-run-next");
    idle(cx, &s);
    assert!(next_focused(&s, cx), "another step can run: Run next");

    // A step's own button ends on that step's row.
    let (s, cx) = open(cx, FixturePipeline::chosen().all_pass());
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    assert!(row_focused(&s, cx, 0), "focus returns to the step it ran");
}

#[gpui::test]
fn focus_moves_to_step_when_it_starts_running(cx: &mut TestAppContext) {
    let gate = StepGate::new();
    let backend = FixturePipeline::chosen().with_gate(&gate, Duration::from_secs(20));
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-1");
    until(cx, &s, |m| m.running() == Some(StepId::Verify));
    assert!(row_focused(&s, cx, 0), "the running step's row has focus");
    assert!(!next_focused(&s, cx));
    gate.open();
    idle(cx, &s);
}

#[gpui::test]
fn loading_renders_header_only(cx: &mut TestAppContext) {
    let body = [
        "pipeline-folder-input",
        "pipeline-browse",
        "pipeline-run-next",
        "pipeline-run-all",
        "pipeline-step-1",
    ];
    let ((s, cx), gate) = open_with(cx, FixturePipeline::chosen(), true);
    let gate = gate.expect("gate installed");
    cx.run_until_parked();
    assert!(
        s.model.read_with(cx, |m, _| m.loading()),
        "gate closed: loading"
    );
    assert!(has(cx, "pipeline-header"), "header while loading");
    crate::app::tests::assert_header_only(cx, "pipeline-page", "pipeline-header");
    for name in body {
        assert!(!has(cx, name), "{name} drawn while loading");
    }

    gate.open();
    idle(cx, &s);
    assert!(!s.model.read_with(cx, |m, _| m.loading()), "loaded");
    assert!(has(cx, "pipeline-header"));
    for name in body {
        assert!(has(cx, name), "{name} missing once loaded");
    }
}

#[gpui::test]
fn queued_focus_is_dropped_when_not_current(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen());
    // Focus sits outside the view, as the shell's controls do while another
    // tool was showing; a move queued meanwhile must not take it.
    let outside = cx.update(|_, cx| cx.focus_handle());
    cx.update(|window, cx| outside.focus(window, cx));
    s.view.update(cx, |v, cx| {
        v.focus = Some(super::Target::RunNext);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!next_focused(&s, cx), "the hint did not steal focus");
    assert!(cx.update(|window, _| outside.is_focused(window)));
    assert!(s.view.read_with(cx, |v, _| v.focus.is_none()), "dropped");

    // With focus inside the view, the move applies.
    focus_field(&s, cx);
    s.view.update(cx, |v, cx| {
        v.focus = Some(super::Target::RunNext);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(next_focused(&s, cx), "applied while focus is inside");
}

#[gpui::test]
fn committing_the_shown_folder_with_quotes_resets_the_field(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen());
    focus_field(&s, cx);
    cx.update(|window, cx| {
        let input = s.view.read(cx).input.clone();
        input.update(cx, |i, cx| {
            i.set_value("  \"C:\\Deliveries\\2026-10\"  ", window, cx);
        });
    });
    press(cx, "enter");
    idle(cx, &s);
    assert_eq!(field(&s, cx), "C:\\Deliveries\\2026-10");
    assert_eq!(folder(&s, cx).as_deref(), Some("C:\\Deliveries\\2026-10"));
}

#[gpui::test]
fn long_folder_name_stays_inside_its_cell(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::empty());
    focus_field(&s, cx);
    let long = format!("C:\\Deliveries\\{}", "x".repeat(200));
    cx.simulate_input(&long);
    press(cx, "enter");
    idle(cx, &s);
    assert_eq!(folder(&s, cx).as_deref(), Some(long.as_str()));
    let page = cx.debug_bounds("pipeline-page").expect("page");
    for name in [
        "pipeline-folder-input",
        "pipeline-browse",
        "pipeline-folder-note",
    ] {
        let b = cx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}"));
        assert!(
            b.right() <= page.right(),
            "{name} ends at {:?}, page at {:?}",
            b.right(),
            page.right()
        );
    }
    let bar = cx.debug_bounds("pipeline-run-all").expect("run all");
    assert!(bar.right() <= page.right());
}

#[gpui::test]
fn confirmation_spec_shows_the_folder_in_extra_not_the_body(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen());
    click(cx, "pipeline-run-all");
    let spec = s
        .model
        .read_with(cx, |m, _| super::confirm_spec(m))
        .expect("a confirmation is pending");
    let folder = s
        .model
        .read_with(cx, |m, _| m.pending().map(|(_, f)| f.to_string()))
        .expect("pending");
    assert!(spec.extra.is_some());
    assert!(!spec.body.contains(&folder), "no path in the body");
}

fn database(fixture: PipelineFixture) -> FixturePipeline {
    FixturePipeline::from_fixture(fixture)
}

fn report_path(s: &Screen, cx: &mut VisualTestContext) -> PathBuf {
    s.model.read_with(cx, |m, _| {
        m.report_path(StepId::CheckDatabase)
            .expect("a report")
            .to_path_buf()
    })
}

#[gpui::test]
fn five_steps_and_lock_line(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, FixturePipeline::chosen());
    for n in 1..=5 {
        assert!(has(cx, tag("pipeline-step", n)));
        assert!(has(cx, tag("pipeline-run", n)));
    }
    assert!(has(cx, "pipeline-lock-5"));
    assert_eq!(
        text::runs_after(StepId::CheckDatabase),
        "Runs after Check database passes."
    );
    s.view.read_with(cx, |v, _| assert_eq!(v.rows.len(), 5));
}

#[gpui::test]
fn database_fixture_shows_problems_and_report(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, database(PipelineFixture::Database));
    for name in [
        "pipeline-issues-4",
        "pipeline-report-4",
        "pipeline-open-report-4",
        "pipeline-show-report-4",
        "pipeline-lock-5",
    ] {
        assert!(has(cx, name), "{name}");
    }
    assert!(!has(cx, "pipeline-not-listed-4"));
    assert_eq!(
        status(&s, cx, StepId::CheckDatabase),
        StepStatus::Problems(3)
    );
}

#[gpui::test]
fn database_many_shows_not_listed_line(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, database(PipelineFixture::DatabaseMany));
    assert_eq!(
        status(&s, cx, StepId::CheckDatabase),
        StepStatus::Problems(422)
    );
    let list = cx.debug_bounds("pipeline-issues-4").expect("list");
    let line = cx
        .debug_bounds("pipeline-not-listed-4")
        .expect("not listed");
    let report = cx.debug_bounds("pipeline-report-4").expect("report row");
    assert!(line.top() >= list.bottom(), "below the list");
    assert!(line.bottom() <= report.top(), "above the report row");
    assert_eq!(
        text::not_listed(412),
        "412 more problems are not listed here."
    );
}

#[gpui::test]
fn database_no_report_has_no_report_actions(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, database(PipelineFixture::DatabaseNoReport));
    assert!(has(cx, "pipeline-issues-4"));
    for name in [
        "pipeline-report-4",
        "pipeline-open-report-4",
        "pipeline-show-report-4",
    ] {
        assert!(!has(cx, name), "{name}");
    }
    let summary = s.model.read_with(cx, |m, _| {
        m.session().expect("session").steps[3]
            .report
            .as_ref()
            .expect("report")
            .summary
            .clone()
    });
    assert!(summary.ends_with("No report was written."), "{summary}");
}

#[gpui::test]
fn passed_check_shows_report_row(cx: &mut TestAppContext) {
    let backend = database(PipelineFixture::Database).with_behavior(
        StepId::CheckDatabase,
        Behavior::Report {
            summary: "library.db: checked.".into(),
            issues: Vec::new(),
            unlisted: 0,
            report: Some(PathBuf::from(
                "C:\\Deliveries\\2026-10\\database-check-report.txt",
            )),
        },
    );
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-4");
    idle(cx, &s);
    assert_eq!(status(&s, cx, StepId::CheckDatabase), StepStatus::Passed);
    assert!(has(cx, "pipeline-report-4"));
    assert!(!has(cx, "pipeline-issues-4"));
    assert!(!has(cx, "pipeline-not-listed-4"));
}

#[gpui::test]
fn open_report_click_opens_with_system(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, database(PipelineFixture::Database));
    let path = report_path(&s, cx);
    click(cx, "pipeline-open-report-4");
    assert_eq!(s.fake.calls(), vec![PlatformCall::OpenWithSystem(path)]);
}

#[gpui::test]
fn show_in_folder_click_reveals(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, database(PipelineFixture::Database));
    let path = report_path(&s, cx);
    click(cx, "pipeline-show-report-4");
    assert_eq!(s.fake.calls(), vec![PlatformCall::Reveal(path)]);
}

#[gpui::test]
fn report_buttons_by_keyboard(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, database(PipelineFixture::Database));
    let path = report_path(&s, cx);
    let open = s.view.read_with(cx, |v, _| v.report_focus[3][0].clone());
    cx.update(|window, cx| open.focus(window, cx));
    cx.run_until_parked();
    press(cx, "enter");
    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(
        s.fake.calls(),
        vec![
            PlatformCall::OpenWithSystem(path.clone()),
            PlatformCall::Reveal(path),
        ]
    );
}

#[gpui::test]
fn open_report_refusal_shows_inline_banner(cx: &mut TestAppContext) {
    let (s, cx) = open(cx, database(PipelineFixture::Database));
    let refuse = |s: &Screen| {
        s.fake.answer_open(Err(OpenError {
            detail: "no handler".into(),
        }));
    };
    refuse(&s);
    click(cx, "pipeline-open-report-4");
    idle(cx, &s);
    assert!(has(cx, "pipeline-report-error-4"));
    assert!(!has(cx, "pipeline-error"), "not at the top");
    let first = s.model.read_with(cx, |m, _| m.error_generation());
    click(cx, "banner-dismiss");
    assert!(!has(cx, "pipeline-report-error-4"), "dismissed");

    refuse(&s);
    click(cx, "pipeline-show-report-4");
    idle(cx, &s);
    assert!(has(cx, "pipeline-report-error-4"), "shows again");
    assert!(s.model.read_with(cx, |m, _| m.error_generation()) > first);
    click(cx, "banner-dismiss");

    // A Browse failure still shows at the top.
    s.fake.answer_pick(Err(PickError::Failed {
        detail: "no shell".into(),
    }));
    click(cx, "pipeline-browse");
    idle(cx, &s);
    assert!(has(cx, "pipeline-error"));
    assert!(!has(cx, "pipeline-report-error-4"));
}

#[gpui::test]
fn long_root_issue_stays_inside_its_cell(cx: &mut TestAppContext) {
    let backend = FixturePipeline::chosen().with_behavior(
        StepId::Verify,
        Behavior::Problems("Problems found.".into(), vec![(None, "word ".repeat(60))]),
    );
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    let page = cx.debug_bounds("pipeline-page").expect("page");
    for name in ["pipeline-issues-1", "pipeline-step-1"] {
        let b = cx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}"));
        assert!(b.right() <= page.right(), "{name} ends at {:?}", b.right());
    }
}

#[gpui::test]
fn problem_text_wraps_inside_the_step(cx: &mut TestAppContext) {
    let (_s, cx) = open(cx, database(PipelineFixture::DatabaseNoReport));
    for (w, h) in [(1000.0, 700.0), (800.0, 560.0)] {
        cx.simulate_resize(size(px(w), px(h)));
        cx.run_until_parked();
        let step = cx.debug_bounds("pipeline-step-4").expect("step");
        let text = cx.debug_bounds("pipeline-issue-4-1").expect("text");
        assert!(
            text.right() <= step.right(),
            "{w}: ends at {:?}",
            text.right()
        );
        assert!(
            cx.debug_bounds("pipeline-issue-4-4").is_some(),
            "four problems"
        );
        assert!(cx.debug_bounds("pipeline-issue-4-5").is_none(), "only four");
        assert!(
            text.size.height > px(30.0),
            "{w}: wraps ({:?})",
            text.size.height
        );
    }
}

#[gpui::test]
fn short_problems_stay_on_one_line(cx: &mut TestAppContext) {
    for fixture in [PipelineFixture::Database, PipelineFixture::DatabaseMany] {
        let (_s, cx) = open(cx, database(fixture));
        for j in 1..=3 {
            let name: &'static str = Box::leak(format!("pipeline-issue-4-{j}").into_boxed_str());
            let b = cx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}"));
            assert!(
                b.size.height < px(30.0),
                "{name} is one line: {:?}",
                b.size.height
            );
        }
    }
}

#[gpui::test]
fn long_root_issue_text_wraps(cx: &mut TestAppContext) {
    let backend = FixturePipeline::chosen().with_behavior(
        StepId::Verify,
        Behavior::Problems("Problems found.".into(), vec![(None, "word ".repeat(60))]),
    );
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    let page = cx.debug_bounds("pipeline-page").expect("page");
    let list = cx.debug_bounds("pipeline-issues-1").expect("list");
    let text = cx.debug_bounds("pipeline-issue-1-1").expect("text");
    assert!(text.right() <= page.right(), "ends at {:?}", text.right());
    assert!(text.left() > list.left(), "after the bullet");
    assert!(text.size.height > px(30.0), "wraps: {:?}", text.size.height);
}

#[gpui::test]
fn subdirectory_problem_wraps_after_the_name(cx: &mut TestAppContext) {
    let backend = FixturePipeline::chosen().with_behavior(
        StepId::Verify,
        Behavior::Problems(
            "Problems found.".into(),
            vec![(Some("batch".into()), "word ".repeat(60))],
        ),
    );
    let (s, cx) = open(cx, backend);
    click(cx, "pipeline-run-1");
    idle(cx, &s);
    let step = cx.debug_bounds("pipeline-step-1").expect("step");
    let text = cx.debug_bounds("pipeline-issue-1-1").expect("text");
    let name = cx.debug_bounds("pipeline-issue-1-1-name").expect("name");
    assert!(text.right() <= step.right(), "ends at {:?}", text.right());
    assert_eq!(name.left(), text.left(), "the name starts the text");
    assert!(text.size.height > px(30.0), "wraps: {:?}", text.size.height);
    assert!(
        text.bottom() > name.bottom(),
        "the message wraps below the name"
    );
}

#[gpui::test]
fn report_row_wraps_at_minimum_size(cx: &mut TestAppContext) {
    let (_s, cx) = open(cx, database(PipelineFixture::Database));
    cx.simulate_resize(size(px(800.0), px(560.0)));
    cx.run_until_parked();
    let page = cx.debug_bounds("pipeline-page").expect("page");
    for name in [
        "pipeline-report-4",
        "pipeline-open-report-4",
        "pipeline-show-report-4",
    ] {
        let b = cx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}"));
        assert!(b.right() <= page.right(), "{name} ends at {:?}", b.right());
    }
}

#[test]
fn refusal_falls_back_to_the_top_when_the_report_is_gone() {
    use crate::tools::pipeline::model::ViewError;
    let open = ViewError::Open {
        detail: "no handler".into(),
    };
    let dialog = ViewError::Dialog {
        detail: "no shell".into(),
    };
    let id = StepId::CheckDatabase;
    let with_report = |_| true;
    let without_report = |_| false;
    assert!(super::report_error_is_inline(
        Some(&open),
        Some(id),
        with_report
    ));
    // The step's report is gone: the banner goes to the top.
    assert!(!super::report_error_is_inline(
        Some(&open),
        Some(id),
        without_report
    ));
    assert!(!super::report_error_is_inline(
        Some(&open),
        None,
        with_report
    ));
    assert!(!super::report_error_is_inline(
        Some(&dialog),
        Some(id),
        with_report
    ));
    assert!(!super::report_error_is_inline(None, Some(id), with_report));
}

/// Draws once and returns the tooltip recorded for `tag`.
fn tip(cx: &mut VisualTestContext, tag: &str) -> Option<String> {
    fm_ui::probe::begin_frame();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    fm_ui::probe::tooltip(tag)
}

/// Draws once and asserts every button of the latest frame has a tooltip.
fn assert_all_tooltips(cx: &mut VisualTestContext, state: &str) {
    fm_ui::probe::begin_frame();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let controls = fm_ui::probe::controls();
    assert!(!controls.is_empty(), "{state}: no buttons drawn");
    let missing: Vec<_> = controls
        .iter()
        .filter(|c| c.tooltip.as_deref().is_none_or(str::is_empty))
        .map(|c| c.id.clone())
        .collect();
    assert!(missing.is_empty(), "{state}: no tooltip on {missing:?}");
}

fn tooltip_of(what: &str, reason: Option<&str>) -> String {
    fm_ui::text::button_tooltip(Some(what), reason, None).expect("a tooltip")
}

#[gpui::test]
fn every_button_has_a_tooltip(cx: &mut TestAppContext) {
    // Loading: no buttons are drawn, so none lacks a tooltip.
    let ((s, vcx), gate) = open_with(cx, FixturePipeline::chosen(), true);
    assert!(
        s.model.read_with(vcx, |m, _| m.loading()),
        "gate held the load"
    );
    fm_ui::probe::begin_frame();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert!(fm_ui::probe::controls()
        .iter()
        .all(|c| c.tooltip.as_deref().is_some_and(|t| !t.is_empty())));
    gate.expect("gate").open();

    // Load failed (Try again).
    let backend = FailsFirstLoad {
        inner: FixturePipeline::chosen(),
        failed: Arc::default(),
    };
    let (_s, vcx) = open(cx, backend);
    assert_all_tooltips(vcx, "load failed");
    assert_eq!(
        tip(vcx, "pipeline-retry").as_deref(),
        Some(text::RETRY_TOOLTIP)
    );

    for (state, fixture) in [
        ("no folder", FixturePipeline::empty()),
        ("bad folder", FixturePipeline::bad()),
        ("subfolders", FixturePipeline::chosen()),
        ("ran", FixturePipeline::ran()),
        ("demo", FixturePipeline::demo()),
        ("database report", database(PipelineFixture::Database)),
        ("all passed", FixturePipeline::chosen().all_pass()),
    ] {
        let (_s, vcx) = open(cx, fixture);
        assert_all_tooltips(vcx, state);
    }

    // A failed step, with Details closed and open.
    let backend =
        FixturePipeline::chosen().with_behavior(StepId::Verify, Behavior::Fail("disk gone".into()));
    let (s, vcx) = open(cx, backend);
    click(vcx, "pipeline-run-1");
    idle(vcx, &s);
    assert_all_tooltips(vcx, "failed, details closed");
    click(vcx, "pipeline-details-1");
    assert_all_tooltips(vcx, "failed, details open");

    // A step running.
    let gate = StepGate::new();
    let backend = FixturePipeline::chosen().with_gate(&gate, Duration::from_secs(20));
    let (s, vcx) = open(cx, backend);
    click(vcx, "pipeline-run-next");
    until(vcx, &s, |m| m.running() == Some(StepId::Verify));
    assert_all_tooltips(vcx, "step running");
    gate.open();
    idle(vcx, &s);

    // Run all running, behind its confirmation.
    let gate = StepGate::new();
    let backend = FixturePipeline::chosen().with_gate(&gate, Duration::from_secs(20));
    let (s, vcx) = open(cx, backend);
    click(vcx, "pipeline-run-all");
    assert_all_tooltips(vcx, "run all confirmation");
    click(vcx, "dialog-confirm");
    until(vcx, &s, PipelineModel::running_all);
    assert_all_tooltips(vcx, "run all running");
    gate.open();
    idle(vcx, &s);

    // Confirmation of one step.
    let (s, vcx) = open(cx, FixturePipeline::chosen().all_pass());
    click(vcx, "pipeline-run-1");
    idle(vcx, &s);
    click(vcx, "pipeline-run-2");
    assert_all_tooltips(vcx, "step confirmation");

    // An error banner.
    let (s, vcx) = open(cx, FixturePipeline::empty());
    s.fake.answer_pick(Err(PickError::Failed {
        detail: "no shell".into(),
    }));
    click(vcx, "pipeline-browse");
    idle(vcx, &s);
    assert!(has(vcx, "pipeline-error"));
    assert_all_tooltips(vcx, "error banner");
}

#[gpui::test]
fn run_tooltips_say_why_disabled(cx: &mut TestAppContext) {
    let (_s, vcx) = open(cx, FixturePipeline::empty());
    assert_eq!(
        tip(vcx, "pipeline-run-all"),
        Some(tooltip_of(
            text::RUN_ALL_TOOLTIP,
            Some(text::REASON_NO_FOLDER)
        ))
    );
    assert_eq!(
        tip(vcx, "pipeline-run-next"),
        Some(tooltip_of(
            text::RUN_NEXT_TOOLTIP,
            Some(text::REASON_NO_FOLDER)
        ))
    );
    // Enabled: the tooltip alone.
    assert_eq!(
        tip(vcx, "pipeline-browse").as_deref(),
        Some(text::BROWSE_TOOLTIP)
    );

    // While a step runs, Browse says why.
    let gate = StepGate::new();
    let backend = FixturePipeline::chosen().with_gate(&gate, Duration::from_secs(20));
    let (s, vcx) = open(cx, backend);
    assert_eq!(
        tip(vcx, "pipeline-run-1"),
        Some(text::run_tooltip(StepId::Verify))
    );
    click(vcx, "pipeline-run-next");
    until(vcx, &s, |m| m.running() == Some(StepId::Verify));
    assert_eq!(
        tip(vcx, "pipeline-browse"),
        Some(tooltip_of(text::BROWSE_TOOLTIP, Some(text::REASON_RUNNING)))
    );
    assert_eq!(
        tip(vcx, "pipeline-run-1"),
        Some(tooltip_of(
            &text::run_tooltip(StepId::Verify),
            Some(text::REASON_RUNNING)
        ))
    );
    gate.open();
    idle(vcx, &s);

    // After every step passed, Run next says so.
    let (s, vcx) = open(cx, FixturePipeline::chosen().all_pass());
    s.model.update(vcx, PipelineModel::request_all);
    vcx.run_until_parked();
    click(vcx, "dialog-confirm");
    idle(vcx, &s);
    assert!(s.model.read_with(vcx, |m, _| m.all_passed()));
    assert_eq!(
        tip(vcx, "pipeline-run-next"),
        Some(tooltip_of(text::RUN_NEXT_TOOLTIP, Some(text::ALL_PASSED)))
    );
}

#[gpui::test]
fn locked_step_tooltip_names_the_step_before(cx: &mut TestAppContext) {
    let (_s, vcx) = open(cx, FixturePipeline::chosen());
    assert_eq!(
        tip(vcx, "pipeline-run-3"),
        Some(tooltip_of(
            &text::run_tooltip(StepId::Schedule),
            Some(&text::runs_after(StepId::RunBatch))
        ))
    );
    assert_eq!(
        tip(vcx, "pipeline-run-2"),
        Some(tooltip_of(
            &text::run_tooltip(StepId::RunBatch),
            Some(&text::runs_after(StepId::Verify))
        ))
    );
}

#[gpui::test]
fn report_buttons_explain(cx: &mut TestAppContext) {
    let (_s, vcx) = open(cx, database(PipelineFixture::Database));
    assert_eq!(
        tip(vcx, "pipeline-open-report-4").as_deref(),
        Some(text::OPEN_REPORT_TOOLTIP)
    );
    assert_eq!(
        tip(vcx, "pipeline-show-report-4").as_deref(),
        Some(text::SHOW_REPORT_TOOLTIP)
    );

    let backend =
        FixturePipeline::chosen().with_behavior(StepId::Verify, Behavior::Fail("disk gone".into()));
    let (s, vcx) = open(cx, backend);
    click(vcx, "pipeline-run-1");
    idle(vcx, &s);
    let closed = tip(vcx, "pipeline-details-1").expect("closed tooltip");
    assert!(closed.starts_with("Show "), "{closed}");
    assert!(closed.contains(fm_ui::text::DETAILS_WHAT), "{closed}");
    click(vcx, "pipeline-details-1");
    let open = tip(vcx, "pipeline-details-1").expect("open tooltip");
    assert!(open.starts_with("Hide "), "{open}");
}

#[gpui::test]
fn confirm_buttons_explain(cx: &mut TestAppContext) {
    let (s, vcx) = open(cx, FixturePipeline::chosen().all_pass());
    click(vcx, "pipeline-run-1");
    idle(vcx, &s);
    click(vcx, "pipeline-run-2");
    assert_eq!(
        tip(vcx, "dialog-confirm").as_deref(),
        Some(text::CONFIRM_STEP_TOOLTIP)
    );
    assert_eq!(
        tip(vcx, "dialog-cancel").as_deref(),
        Some(text::CONFIRM_CANCEL_TOOLTIP)
    );
    press(vcx, "escape");
    assert!(!has(vcx, "dialog-cancel"));

    click(vcx, "pipeline-run-all");
    assert_eq!(
        tip(vcx, "dialog-confirm").as_deref(),
        Some(text::CONFIRM_ALL_TOOLTIP)
    );
    // Focus starts on Cancel: Enter closes.
    press(vcx, "enter");
    assert!(!has(vcx, "dialog-cancel"));
    assert!(s
        .model
        .read_with(vcx, |m, _| m.pending().is_none() && !m.busy()));
    // Step 2 never ran: it is not run, the steps after it still wait.
    idle(vcx, &s);
    assert_eq!(status(&s, vcx, StepId::Verify), StepStatus::Passed);
    assert_eq!(status(&s, vcx, StepId::RunBatch), StepStatus::NotRun);
    for id in [StepId::Schedule, StepId::CheckDatabase] {
        assert_eq!(status(&s, vcx, id), StepStatus::Waiting, "{id:?}");
    }
}

/// Every status cell and every Run button, left x and width.
fn columns(cx: &mut VisualTestContext, state: &str) {
    let mut status_x = None;
    let mut run_x = None;
    for n in 1..=text::STEP_IDS.len() {
        let st = cx
            .debug_bounds(tag("pipeline-status", n))
            .unwrap_or_else(|| panic!("{state}: no status {n}"));
        let run = cx
            .debug_bounds(tag("pipeline-run", n))
            .unwrap_or_else(|| panic!("{state}: no run {n}"));
        assert!((f32::from(st.size.width) - super::steps::STATUS_WIDTH).abs() < 0.5);
        assert!((f32::from(run.size.width) - super::steps::RUN_WIDTH).abs() < 0.5);
        let sx = *status_x.get_or_insert(st.left());
        let rx = *run_x.get_or_insert(run.left());
        assert!(
            (f32::from(st.left()) - f32::from(sx)).abs() < 0.5,
            "{state}: status {n} starts at {:?}, not {sx:?}",
            st.left()
        );
        assert!(
            (f32::from(run.left()) - f32::from(rx)).abs() < 0.5,
            "{state}: run {n} starts at {:?}, not {rx:?}",
            run.left()
        );
    }
}

#[gpui::test]
fn status_and_run_columns_line_up(cx: &mut TestAppContext) {
    let gate = StepGate::new();
    let backend = FixturePipeline::chosen()
        .all_pass()
        .with_gate(&gate, Duration::from_secs(20));
    let (s, cx) = open(cx, backend);
    columns(cx, "not run");
    click(cx, "pipeline-run-1");
    until(cx, &s, |m| m.running() == Some(StepId::Verify));
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::Running);
    columns(cx, "running");
    gate.open();
    idle(cx, &s);
    assert_eq!(status(&s, cx, StepId::Verify), StepStatus::Passed);
    columns(cx, "passed");
}

#[gpui::test]
fn status_column_wraps_at_the_minimum_window(cx: &mut TestAppContext) {
    let (_s, cx) = open(cx, FixturePipeline::chosen());
    // 800 px window, less the 192 px sidebar: the status and Run wrap under
    // the text together.
    cx.simulate_resize(size(px(608.0), px(800.0)));
    cx.run_until_parked();
    for n in 1..=text::STEP_IDS.len() {
        let st = cx.debug_bounds(tag("pipeline-status", n)).expect("status");
        let run = cx.debug_bounds(tag("pipeline-run", n)).expect("run");
        let text = cx.debug_bounds(tag("pipeline-text", n)).expect("text");
        assert!(st.top() >= text.bottom(), "status {n} wraps under the text");
        assert!(run.top() >= text.bottom(), "run {n} wraps under the text");
    }
}

/// Checks one width: status and Run share a vertical centre, Run is right of the status,
/// neither overlaps the text, and a wrapped status starts at the text's x.
fn check_cluster(cx: &mut VisualTestContext, width: f32) {
    cx.simulate_resize(size(px(width), px(800.0)));
    cx.run_until_parked();
    let mut checked_panel = false;
    for n in 1..=text::STEP_IDS.len() {
        let st = cx.debug_bounds(tag("pipeline-status", n)).expect("status");
        let run = cx.debug_bounds(tag("pipeline-run", n)).expect("run");
        let text = cx.debug_bounds(tag("pipeline-text", n)).expect("text");
        assert!(!st.intersects(&text), "{width}: status {n} overlaps text");
        assert!(!run.intersects(&text), "{width}: run {n} overlaps text");
        assert!(
            (f32::from(st.center().y) - f32::from(run.center().y)).abs() < 0.5,
            "{width}: status {n} and run {n} differ in vertical centre"
        );
        assert!(run.left() >= st.right(), "{width}: run {n} left of status");
        if st.top() >= text.bottom() {
            assert!(
                (f32::from(st.left()) - f32::from(text.left())).abs() < 0.5,
                "{width}: wrapped status {n} not at the text column"
            );
        }
        // The result panel, when the step has one, starts at the text column.
        if let Some(panel) = cx.debug_bounds(tag("pipeline-issues", n)) {
            assert!(
                (f32::from(panel.left()) - f32::from(text.left())).abs() < 0.5,
                "{width}: result panel {n} not at the text column"
            );
            checked_panel = true;
        }
    }
    assert!(checked_panel, "{width}: the fixture shows a result panel");
}

#[gpui::test]
fn status_and_run_wrap_together(cx: &mut TestAppContext) {
    let (_s, cx) = open(cx, FixturePipeline::demo());
    for width in 600..=640 {
        #[expect(clippy::cast_precision_loss, reason = "small test widths")]
        check_cluster(cx, width as f32);
    }
    check_cluster(cx, 420.0);
    let st = cx.debug_bounds(tag("pipeline-status", 1)).expect("status");
    let text = cx.debug_bounds(tag("pipeline-text", 1)).expect("text");
    assert!(
        st.top() >= text.bottom(),
        "420: the status wraps under the text"
    );
}
