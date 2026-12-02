//! The five Schedule Creator scenarios of the user manual. Every one is a
//! 1000x700 window over a fixture backend.

use super::super::{Scenario, Step};
use crate::tools::schedule::fixtures::ScheduleFixture;
use crate::tools::{Backend, FixtureId, ToolId};
use crate::AppSetup;

const SIZE: (f32, f32) = (1000.0, 700.0);

fn with(setup: &mut AppSetup, fixture: ScheduleFixture) {
    setup.backends.schedule = Backend::Fixture(FixtureId::Schedule(fixture));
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

/// The five scenarios, in the manual's order. The ready fixture's apply ends
/// `ParseNotImplemented`, which `schedule-notimpl` shows.
#[must_use]
pub fn all() -> Vec<Scenario> {
    vec![
        scenario(
            "schedule-empty",
            |s| with(s, ScheduleFixture::Empty),
            &[Step::SelectTool(ToolId::Schedule), Step::WaitIdle],
        ),
        scenario(
            "schedule-ready",
            |s| with(s, ScheduleFixture::Ready),
            &[Step::SelectTool(ToolId::Schedule), Step::WaitIdle],
        ),
        scenario(
            "schedule-bad",
            |s| with(s, ScheduleFixture::Bad),
            &[Step::SelectTool(ToolId::Schedule), Step::WaitIdle],
        ),
        scenario(
            "schedule-confirm",
            |s| with(s, ScheduleFixture::Ready),
            &[
                Step::SelectTool(ToolId::Schedule),
                Step::Click("schedule-apply"),
                Step::WaitIdle,
            ],
        ),
        scenario(
            "schedule-notimpl",
            |s| with(s, ScheduleFixture::Ready),
            &[
                Step::SelectTool(ToolId::Schedule),
                Step::Click("schedule-apply"),
                Step::WaitIdle,
                Step::Click("dialog-confirm"),
                Step::WaitIdle,
            ],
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

    #[gpui::test]
    fn steps_play(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        for s in all() {
            let mut setup = AppSetup::for_tests();
            (s.setup)(&mut setup);
            let backends = setup.backends;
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
                if matches!(step, Step::SelectTool(_)) {
                    wait_for(vcx, "schedule-apply", s.name);
                }
                vcx.run_until_parked();
            }
            let drawn = |vcx: &mut gpui::VisualTestContext, tag: &'static str| {
                vcx.debug_bounds(tag).is_some()
            };
            let name = s.name;
            assert_eq!(
                drawn(vcx, "dialog-confirm"),
                name == "schedule-confirm",
                "{name}: dialog"
            );
            assert_eq!(
                drawn(vcx, "schedule-error"),
                name == "schedule-notimpl",
                "{name}: error banner"
            );
            // Only the empty and bad fixtures leave Add to XML... without a
            // reason line.
            assert_eq!(
                drawn(vcx, "schedule-reason"),
                matches!(name, "schedule-empty" | "schedule-bad"),
                "{name}: reason under Add"
            );
            assert_eq!(
                drawn(vcx, "schedule-text-error"),
                name == "schedule-bad",
                "{name}: slot error"
            );
        }
    }
}
