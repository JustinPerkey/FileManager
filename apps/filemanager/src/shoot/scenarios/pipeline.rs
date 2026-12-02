//! The six Pipeline scenarios of the user manual. Every one is a 1000x700
//! window over a fixture backend.

use super::super::{Scenario, Step};
use crate::tools::pipeline::fixtures::PipelineFixture;
use crate::tools::{Backend, FixtureId, ToolId};
use crate::AppSetup;

const SIZE: (f32, f32) = (1000.0, 700.0);

fn with(setup: &mut AppSetup, fixture: PipelineFixture) {
    setup.backends.pipeline = Backend::Fixture(FixtureId::Pipeline(fixture));
}

fn scenario(name: &'static str, setup: fn(&mut AppSetup), steps: &'static [Step]) -> Scenario {
    Scenario {
        name,
        size: SIZE,
        setup,
        steps,
        clip: None,
    }
}

/// The six scenarios, in the manual's order.
#[must_use]
pub fn all() -> Vec<Scenario> {
    vec![
        scenario(
            "pipeline-empty",
            |s| with(s, PipelineFixture::Empty),
            &[Step::SelectTool(ToolId::Pipeline), Step::WaitIdle],
        ),
        scenario(
            "pipeline-chosen",
            |s| with(s, PipelineFixture::Chosen),
            &[Step::SelectTool(ToolId::Pipeline), Step::WaitIdle],
        ),
        scenario(
            "pipeline-bad",
            |s| with(s, PipelineFixture::Bad),
            &[Step::SelectTool(ToolId::Pipeline), Step::WaitIdle],
        ),
        scenario(
            "pipeline-runall",
            |s| with(s, PipelineFixture::Chosen),
            &[
                Step::SelectTool(ToolId::Pipeline),
                Step::Click("pipeline-run-all"),
                Step::WaitIdle,
            ],
        ),
        scenario(
            "pipeline-running",
            |s| with(s, PipelineFixture::Slow),
            &[
                // A busy button draws a spinner; freeze it so two runs match.
                Step::Call(|_, cx| cx.set_reduce_motion(true)),
                Step::SelectTool(ToolId::Pipeline),
                Step::Click("pipeline-run-next"),
                Step::Wait(600),
            ],
        ),
        // `Ran` starts with step 1 already finished as Not implemented, so
        // no Worker job has to be awaited.
        scenario(
            "pipeline-ran",
            |s| with(s, PipelineFixture::Ran),
            &[Step::SelectTool(ToolId::Pipeline), Step::WaitIdle],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::app::shell::test_support::open;
    use crate::shoot::steps;

    /// Runs the loop until `tag` is drawn, up to 20 s: the model loads on a
    /// real worker thread.
    fn wait_for(vcx: &mut gpui::VisualTestContext, tag: &'static str, scenario: &str) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        loop {
            vcx.run_until_parked();
            if vcx.debug_bounds(tag).is_some() {
                return;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "{scenario}: {tag} never drawn"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// The tag that shows the model has loaded and the folder is settled.
    fn ready_tag(name: &str) -> &'static str {
        match name {
            "pipeline-empty" => "pipeline-folder-input",
            "pipeline-bad" => "pipeline-field-error",
            _ => "pipeline-folder-note",
        }
    }

    #[gpui::test]
    fn steps_play(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        for s in all() {
            let mut setup = AppSetup::for_tests();
            (s.setup)(&mut setup);
            let backends = setup.backends;
            // `open` installs neutral fixtures first; the slot reads the set
            // when it is built, so install this scenario's set at that point.
            let (_, vcx) = open(cx, move |window, cx| {
                cx.set_global(backends);
                crate::tools::build(window, cx)
            });
            vcx.update(|window, _| window.activate_window());
            let handle = *vcx.cx.windows().last().expect("a window");
            for step in s.steps {
                if matches!(step, Step::SelectTool(_)) {
                    vcx.cx
                        .update(|cx| steps::apply(step, handle, cx))
                        .unwrap_or_else(|e| panic!("{}: {e}", s.name));
                    wait_for(vcx, ready_tag(s.name), s.name);
                    continue;
                }
                vcx.cx
                    .update(|cx| steps::apply(step, handle, cx))
                    .unwrap_or_else(|e| panic!("{}: {e}", s.name));
                vcx.run_until_parked();
            }
            let drawn = |vcx: &mut gpui::VisualTestContext, tag: &'static str| {
                vcx.debug_bounds(tag).is_some()
            };
            let name = s.name;
            let dialog = drawn(vcx, "dialog-confirm");
            assert_eq!(dialog, name == "pipeline-runall", "{name}: dialog");
            let note = drawn(vcx, "pipeline-folder-note");
            let error = drawn(vcx, "pipeline-field-error");
            match name {
                "pipeline-empty" => assert!(!note && !error, "{name}: no folder"),
                "pipeline-bad" => assert!(error && !note, "{name}: field error"),
                _ => assert!(note && !error, "{name}: folder set"),
            }
            if matches!(
                name,
                "pipeline-chosen" | "pipeline-running" | "pipeline-ran"
            ) {
                for lock in ["pipeline-lock-2", "pipeline-lock-3", "pipeline-lock-4"] {
                    assert!(drawn(vcx, lock), "{name}: {lock}");
                }
            }
        }
    }
}
