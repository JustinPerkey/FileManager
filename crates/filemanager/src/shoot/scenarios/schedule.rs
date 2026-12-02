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
            &[
                Step::SelectTool(ToolId::Schedule),
                Step::WaitFor("schedule-apply"),
                Step::WaitIdle,
            ],
        ),
        scenario(
            "schedule-ready",
            |s| with(s, ScheduleFixture::Ready),
            &[
                Step::SelectTool(ToolId::Schedule),
                Step::WaitFor("schedule-apply"),
                Step::WaitIdle,
            ],
        ),
        scenario(
            "schedule-bad",
            |s| with(s, ScheduleFixture::Bad),
            &[
                Step::SelectTool(ToolId::Schedule),
                Step::WaitFor("schedule-apply"),
                Step::WaitIdle,
            ],
        ),
        scenario(
            "schedule-confirm",
            |s| with(s, ScheduleFixture::Ready),
            &[
                Step::SelectTool(ToolId::Schedule),
                Step::WaitFor("schedule-apply"),
                Step::Click("schedule-apply"),
                Step::WaitIdle,
            ],
        ),
        scenario(
            "schedule-notimpl",
            |s| with(s, ScheduleFixture::Ready),
            &[
                Step::SelectTool(ToolId::Schedule),
                Step::WaitFor("schedule-apply"),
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
    use crate::shoot::steps::test_player::{play, settle};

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
                play(vcx, handle, step).unwrap_or_else(|e| panic!("{}: {e}", s.name));
            }
            settle(vcx);
            let drawn = |_: &mut gpui::VisualTestContext, tag: &'static str| {
                crate::app::probe::bounds(tag).is_some()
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
