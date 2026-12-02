//! The nineteen Tar Packager scenarios of the user manual. Every one is a
//! 1366x800 window over a fixture backend that starts in the named state.
//!
//! A build runs on a worker thread, so a step that starts one is followed by
//! a `Wait` (`WaitIdle` does not await it). The drop does the same.

use super::super::{Scenario, Step};
use crate::tools::tarpack::fixtures::TarpackFixture;
use crate::tools::{Backend, FixtureId, ToolId};
use crate::AppSetup;

/// The model loads on a worker thread: the first frame has no buttons yet, so
/// a click straight after `SelectTool` finds no tag. `WaitIdle` does not
/// await the load.
const LOAD_MS: u64 = 400;

const SIZE: (f32, f32) = (1366.0, 800.0);

fn with(setup: &mut AppSetup, fixture: TarpackFixture) {
    setup.backends.tarpack = Backend::Fixture(FixtureId::Tarpack(fixture));
}

/// The four files of the drop shot: three match the manifest, one does not.
const DROPPED: &[&str] = &[
    r"C:\Builds\gateway\release\gateway",
    r"C:\Builds\gateway\scripts\start.sh",
    r"C:\Builds\gateway\config\gateway.conf",
    r"C:\Builds\gateway\README.md",
];

fn scenario(
    name: &'static str,
    setup: fn(&mut AppSetup),
    steps: &'static [Step],
    clip: Option<&'static str>,
) -> Scenario {
    Scenario {
        name,
        size: SIZE,
        setup,
        steps,
        clip,
    }
}

/// The nineteen scenarios, in the manual's order.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one table of nineteen short scenarios"
)]
pub fn all() -> Vec<Scenario> {
    use TarpackFixture as F;
    vec![
        scenario(
            "tarpack-empty",
            |s| with(s, F::Empty),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-loaded",
            |s| with(s, F::Loaded),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-recent",
            |s| with(s, F::Recent),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Click("tarpack-recent"),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-shortcuts",
            |s| with(s, F::Shortcuts),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Click("tarpack-shortcuts"),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-drag",
            |s| with(s, F::Drag),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::DragEnter(&[r"C:\Builds\gateway"]),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-dropped",
            |s| with(s, F::Dropped),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Drop(DROPPED),
                Step::Wait(200),
            ],
            None,
        ),
        scenario(
            "tarpack-partial",
            |s| with(s, F::Partial),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-ready",
            |s| with(s, F::Ready),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-buildbar",
            |s| with(s, F::BuildBar),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            Some("tarpack-build-bar"),
        ),
        // The fixture reports progress at once and holds the build there.
        scenario(
            "tarpack-building",
            |s| with(s, F::Building),
            &[
                // A busy button draws a spinner; freeze it so two runs match.
                Step::Call(|_, cx| cx.set_reduce_motion(true)),
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Click("tarpack-build"),
                Step::Wait(500),
            ],
            None,
        ),
        scenario(
            "tarpack-result",
            |s| with(s, F::Result),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Click("tarpack-build"),
                Step::Wait(300),
            ],
            None,
        ),
        scenario(
            "tarpack-result-partial",
            |s| with(s, F::ResultPartial),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Click("tarpack-build"),
                Step::Wait(300),
            ],
            Some("tarpack-build-result"),
        ),
        // The output exists, so the first click opens the Replace dialog.
        scenario(
            "tarpack-replace",
            |s| with(s, F::Replace),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Click("tarpack-build"),
                Step::Wait(300),
            ],
            None,
        ),
        scenario(
            "tarpack-errors",
            |s| with(s, F::Errors),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-withheld",
            |s| with(s, F::Withheld),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-missing",
            |s| with(s, F::Missing),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-changed",
            |s| with(s, F::Changed),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Watcher(ToolId::Tarpack),
                Step::WaitIdle,
            ],
            None,
        ),
        scenario(
            "tarpack-dev",
            |s| with(s, F::Dev),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Keys("ctrl-alt-shift-d"),
                Step::WaitIdle,
            ],
            Some("tarpack-header"),
        ),
        scenario(
            "tarpack-dev-result",
            |s| with(s, F::DevResult),
            &[
                Step::SelectTool(ToolId::Tarpack),
                Step::Wait(LOAD_MS),
                Step::Keys("ctrl-alt-shift-d"),
                Step::Click("tarpack-build"),
                Step::Wait(300),
            ],
            Some("tarpack-build-result"),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::app::probe;
    use crate::app::shell::test_support::open;
    use crate::shoot::steps;

    /// Whether `tag` is drawn in the latest frame. Only a probe tag counts:
    /// that is all the harness resolves a click or a clip by.
    fn drawn(_: &mut gpui::VisualTestContext, tag: &'static str) -> bool {
        probe::bounds(tag).is_some()
    }

    /// Lets worker threads report back for `ms` milliseconds.
    fn pass(vcx: &mut gpui::VisualTestContext, ms: u64) {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        while std::time::Instant::now() < end {
            vcx.run_until_parked();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        vcx.run_until_parked();
    }

    #[test]
    fn nineteen_scenarios_with_unique_names() {
        let all = all();
        assert_eq!(all.len(), 19);
        let mut names: Vec<_> = all.iter().map(|s| s.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 19);
        assert!(all.iter().all(|s| s.size == SIZE));
        assert_eq!(all.iter().filter(|s| s.clip.is_some()).count(), 4);
        // The busy button's spinner is frozen first, or two runs differ.
        let building = all.iter().find(|s| s.name == "tarpack-building").unwrap();
        assert!(matches!(building.steps[0], Step::Call(_)));
    }

    /// The player draws no frame between steps that are not waits. A tool
    /// other than the first loads on a worker thread, so a click straight
    /// after `SelectTool` finds no tag: a wait must come between.
    #[test]
    fn a_wait_separates_select_tool_from_the_first_click() {
        for s in all() {
            let mut waited = false;
            for step in s.steps {
                match step {
                    Step::SelectTool(_) => waited = false,
                    Step::Wait(_) | Step::WaitIdle => waited = true,
                    Step::Click(_) | Step::Drop(_) | Step::DragEnter(_) | Step::Watcher(_) => {
                        assert!(waited, "{}: acts before the tool has drawn", s.name);
                    }
                    _ => {}
                }
            }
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
            let name = s.name;
            for step in s.steps {
                vcx.cx
                    .update(|cx| steps::apply(step, handle, cx))
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
                // As the player does: no waiting but its own.
                match step {
                    Step::Wait(ms) => pass(vcx, *ms),
                    Step::WaitIdle => pass(vcx, 100),
                    _ => {}
                }
            }
            // The player settles before it captures.
            pass(vcx, 100);
            // Clipped scenarios name a region that must be drawn.
            if let Some(clip) = s.clip {
                assert!(
                    probe::bounds(clip).is_some(),
                    "{name}: clip tag {clip} not drawn"
                );
            }
            let mut expect = |what: &str, tag: &'static str, yes: bool| {
                assert_eq!(drawn(vcx, tag), yes, "{name}: {what}");
            };
            expect(
                "recent menu",
                "tarpack-recent-item-0",
                name == "tarpack-recent",
            );
            expect(
                "shortcuts popover",
                "tarpack-shortcuts-popover",
                name == "tarpack-shortcuts",
            );
            expect("drop overlay", "drop-overlay", name == "tarpack-drag");
            expect(
                "drop result",
                "tarpack-drop-result",
                name == "tarpack-dropped",
            );
            expect(
                "replace dialog",
                "dialog-confirm",
                name == "tarpack-replace",
            );
            expect(
                "changed banner",
                "tarpack-changed",
                name == "tarpack-changed",
            );
            expect(
                "errors region",
                "tarpack-errors",
                matches!(name, "tarpack-errors" | "tarpack-withheld"),
            );
            expect("progress", "tarpack-progress", name == "tarpack-building");
            expect(
                "dev header",
                "tarpack-edit",
                matches!(name, "tarpack-dev" | "tarpack-dev-result"),
            );
            // Which manifest state loaded: rows assigned (row 0 first, row 4
            // last) and whether Create archive is blocked with its reason.
            let (first, last, blocked) = match name {
                "tarpack-loaded" | "tarpack-recent" | "tarpack-shortcuts" | "tarpack-drag" => {
                    (Some(false), Some(false), Some(true))
                }
                "tarpack-partial" => (Some(true), Some(false), Some(false)),
                "tarpack-missing" => (Some(true), Some(true), Some(true)),
                "tarpack-ready" | "tarpack-buildbar" => (Some(true), Some(true), Some(false)),
                _ => (None, None, None),
            };
            if let (Some(first), Some(last), Some(blocked)) = (first, last, blocked) {
                expect("row 0 assigned", "tarpack-clear-0", first);
                expect("row 4 assigned", "tarpack-clear-4", last);
                expect("build blocked reason", "tarpack-build-reason", blocked);
                // A build that leaves entries out says so instead.
                expect(
                    "left-out note",
                    "tarpack-build-note",
                    name == "tarpack-partial",
                );
            }
            let built = matches!(
                name,
                "tarpack-result" | "tarpack-result-partial" | "tarpack-dev-result"
            );
            expect("build result", "tarpack-build-result", built);
        }
    }
}
