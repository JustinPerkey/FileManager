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

    /// Lets worker threads report back for `ms` milliseconds.
    fn pass(vcx: &mut gpui::VisualTestContext, ms: u64) {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        while std::time::Instant::now() < end {
            vcx.run_until_parked();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        vcx.run_until_parked();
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
                vcx.cx
                    .update(|cx| steps::apply(step, handle, cx))
                    .unwrap_or_else(|e| panic!("{}: {e}", s.name));
                // As the player does: no waiting but its own.
                match step {
                    Step::Wait(ms) => pass(vcx, *ms),
                    Step::WaitIdle => pass(vcx, 100),
                    _ => {}
                }
                // The player settles before it captures.
                pass(vcx, 100);
            }
            let drawn = |_: &mut gpui::VisualTestContext, tag: &'static str| {
                crate::app::probe::bounds(tag).is_some()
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
