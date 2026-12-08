# M7 — Screenshot harness: a tag wait only accepts a frame drawn after it began

Status: done (archived). Landed in PR #70 (aa15c37, squash-merged to main 2026-12-08). Previous status: approved 2026-12-08 by the user (AskUserQuestion: "Approve both (Recommended)")
Project: followups   Depends on: none (U5, the Database Manager scenarios,
has landed, 60c8ca4; its scenario files are not touched here)

## Goal

`wait_for_tag` in `crates/fm-shoot/src/lib.rs` (used by `Step::WaitFor`,
`Step::Click` and a scenario's `clip`) accepts a tag only from a frame drawn
after the wait began, and forces that frame, so the real player and the test
player agree; the docs that told scenarios to cover the gap with fixed waits
are corrected.

## Context

### The hazard

Tags resolve from the **latest frame** only (`crates/fm-ui/src/probe.rs`,
module doc: `begin_frame`, which the `Shell`'s tracker canvas calls once per
window draw, advances a per-thread frame counter `FRAME`, and `bounds(name)`
returns a tag only if it was recorded in the current `FRAME`).

The real player (`drive` in `crates/fm-shoot/src/lib.rs`) runs a step such as
`Step::Call` or `Step::Click` synchronously, inside one `cx.update`. The model
changes and notifies, but no frame is drawn until the platform asks for one.
`wait_for_tag` (lib.rs, around line 327) then checks `probe::bounds(tag)`
**before** it requests any frame:

```rust
loop {
    if probe::bounds(tag).is_some() {
        return Ok(());
    }
    ...
    next_frame(cx, window).await?;
}
```

So a `WaitFor(tag)` (or a `Click(tag)`) right after a model change is
answered from the frame drawn **before** the change. If the old state drew
the same tag, the wait returns at once, and the next step runs against a
state that has not been drawn, or clicks the old coordinates.

The test player (`steps::test_player`, `crates/fm-shoot/src/steps.rs`, which
the scenario tests `steps_play` in `crates/fm-shoot/src/scenarios/*.rs` use)
calls `vcx.run_until_parked()` before each check, and a test window is drawn
on every effect flush, so the test player never sees the previous frame.
That is why no test caught this.

Known cases (all in `crates/fm-shoot/src/scenarios/dbmanager.rs`, the
ui-implementer's; **do not edit them**):

- `dbmanager-junction`: `Call(choose_table("contribution"))`, then
  `WaitFor("db-list-row-0")`. Row 0 of the previously shown table is still
  the latest frame's `db-list-row-0`, so the wait returns at once and the
  next `Call` (`open_first(m, cx, "contribution")`, which `expect`s a loaded
  list) can panic.
- `dbmanager-picker`: `Click("db-picker-search")`, `Type("as")`,
  `WaitFor("db-picker-settled")`. The first page's `db-picker-settled` is
  still drawn, so whether the capture shows the filtered rows depends on
  timing.
- `dbmanager-referenced-by`: works around it with a `Step::WaitIdle` before
  `WaitFor("db-sheet-settled")` (with the comment "A frame must draw the
  loading list first"). After this task that `WaitIdle` is redundant but
  harmless; removing it is the ui-implementer's call, not this task's.

### How GPUI delivers a frame (gpui-pre 0.3.12, `src/window.rs`)

`next_frame` (lib.rs) registers `Window::on_next_frame` and polls a flag. In
the platform's request-frame handler, GPUI runs the pending next-frame
callbacks **first**, and only then draws, and only if the window is dirty
(`invalidator.is_dirty() || force_render`). So "a next-frame callback ran"
does not by itself mean "a frame was drawn after the request"; a window that
is not dirty is only presented. `Window::refresh()` marks the window dirty,
so the next request-frame draws. Tests have no frame loop:
`Window::simulate_next_frame` runs the callbacks, and the test app draws a
dirty window on effect flush.

### Decision: count frames, and force one

Do not infer freshness from GPUI's callback order. Make it the checked
condition:

1. **`fm_ui::probe::frame() -> u64`** (new, test and `test-support` builds
   only, like `bounds`): the current value of the per-thread frame counter
   that `begin_frame` advances. It is monotonic: `reset` does not rewind it
   (today `reset` clears the maps and the controls but not `FRAME`; keep it
   so). Document it in the module doc's rules list.
2. **`wait_for_tag` (real player)**: records `start = probe::frame()` when it
   is called. Each attempt marks the window for redraw (`Window::refresh()`)
   and waits for the next frame (the existing `next_frame`, or a variant of it
   that calls `refresh()` in the same `window.update` that registers the
   callback); then it accepts the tag only if `probe::frame() > start` **and**
   `probe::bounds(tag).is_some()`. Otherwise it pauses (`IDLE_PAUSE`) and
   tries again, until `limit`, then fails with the unchanged error
   `tag not found: <tag>`. The first check therefore always happens after at
   least one frame drawn after the call. Whether the first attempt also has
   the `IDLE_PAUSE` before it is the implementer's choice.
3. **`test_player::wait_for_tag` (test player)**: the same rule. It records
   `probe::frame()` at the start, calls `refresh()` on the context's window
   (`vcx.update(|window, _| window.refresh())`) before each
   `run_until_parked`, and accepts the tag only when the counter has moved
   past the start. Same error text, same signature.

Reasons: the counter makes "drawn after the wait began" a fact the code
checks, independent of when GPUI runs callbacks or whether a notify reached
the window; `refresh()` guarantees a draw is due even when the step changed
nothing that notifies (a state reached through `Window` alone, or a model
that did not notify), so the wait cannot stall on a window that is only
presented. Both players apply one rule, so a scenario that passes
`steps_play` behaves the same in the real harness, as far as tags are
concerned.

What this does **not** change: a state reached **asynchronously** (a
`Worker` read, a thread job) can still be one frame or more away; a scenario
waits for it with `WaitFor` on a tag that only the resulting state draws. A
`WaitFor` whose tag is drawn by both the old and the new state still returns
after the first fresh frame. `Step::WaitIdle` (three frames, each after a
30 ms pause) is unchanged, and so are `settle` and `Step::Wait`.

### Rules that bind this task

- The release exe never contains the harness or any `test-support` feature;
  `probe::frame` is compiled only under `cfg(any(test, feature =
  "test-support"))`, like `bounds`, with no non-test stub (nothing outside
  test builds calls it).
- `fm-ui` depends on no domain crate but `fm-core`; nothing depends on
  `fm-shoot`. No new dependency is needed.
- Rust code is `cargo fmt` clean and passes clippy with the `pedantic` group
  (`-D warnings`), for the workspace without `fm-shoot` and for `fm-shoot`
  (which builds the app with `test-support`). Silence a finding only with a
  scoped `#[expect(clippy::<lint>, reason = "...")]`.
- Unit tests are self-contained and touch no real files.
- Ownership: this task edits only backend-owned paths (listed under Files).
  `crates/fm-shoot/src/scenarios/` and every `view/` directory are the
  ui-implementer's: a scenario that M7 shows to be wrong is reported in the
  handback, not fixed.

## Files

Edit:

- `crates/fm-ui/src/probe.rs`: `imp::frame()` and its re-export
  `pub use imp::frame;` under `cfg(any(test, feature = "test-support"))`,
  with a doc comment; the module doc: add `frame` to the rules list, and
  replace the stale sentence "a step that depends on a state a click just
  caused needs `Step::WaitIdle` before the next `Click`" (line 27-29 today)
  with: the harness's tag waits force a redraw and accept only a frame begun
  after the wait (`frame`), so a step after a synchronous state change sees
  that state; a state reached on a worker still needs a wait on a tag only
  it draws. A test in its `mod tests` (below).
- `crates/fm-shoot/src/lib.rs`: `wait_for_tag` (and `next_frame`, if the
  refresh goes there) as decided above; the doc on `Step::WaitFor` (a frame
  drawn after the step began is required; `Click` and `clip` wait the same
  way); the crate doc, see "Stale docs".
- `crates/fm-shoot/src/steps.rs`: `test_player::wait_for_tag` as decided
  above; the `test_player` module doc ("It draws no frame between steps;
  only a wait ... runs the loop") gains that its tag wait forces a redraw and
  needs a frame begun after it, like the real player.
- `crates/fm-shoot/src/tests.rs`: the tests below (the `Late` view and the
  `wait_late` helper may be generalised; keep the two existing tests that use
  them passing unchanged in meaning).
- `crates/filemanager/src/tools/dbmanager/fixtures.rs`: the module doc, see
  "Stale docs". Doc only; no code change in this file.
- `CLAUDE.md`: in the Layout entry for `src/probe.rs` (under `fm-ui/`), one
  phrase naming `frame` (the counter `begin_frame` advances, which the
  harness's tag waits compare). No other change.

Do not edit: `crates/fm-shoot/src/scenarios/**`, any `view/` directory,
`docs/plans/**`, the other tools' `fixtures.rs` (their `Step::Wait` advice is
still true for those tools' scenarios).

### Stale docs

1. **`crates/fm-shoot/src/lib.rs`, crate doc, the `Step::WaitIdle` bullet
   (lines 25-29 today)** says a fixture must answer synchronously "or the
   scenario adds `Step::Wait(ms)`". Rewrite it so it says: `WaitIdle` is a
   fixed settle (three presented frames, each after a short pause) and does
   not await `Worker` jobs, thread jobs or async loads; a scenario waits for
   the state such a job produces with `Step::WaitFor(tag)` on a tag that
   only that state draws; `Step::Wait(ms)` is for timed states (progress)
   and for the tools whose fixtures still say to use it. Add a bullet that
   `WaitFor`, `Click` and `clip` accept a tag only from a frame begun after
   the wait (`probe::frame`), forcing that frame with `Window::refresh`, and
   that the test player applies the same rule.
2. **`crates/filemanager/src/tools/dbmanager/fixtures.rs`, module doc
   (lines 13-51 today: "Edits", "Links and delete", the diagnostics and
   config-reloaded paragraphs, "Timing")** tells scenarios to add
   `Step::Wait(200)` / `Step::Wait(300)` after reads, saves, deletes and the
   config reload. The Database Manager scenarios use no fixed wait at all
   (their test `no_fixed_waits` in `crates/fm-shoot/src/scenarios/dbmanager.rs`
   forbids it); each waits with `Step::WaitFor` on a tag the resulting state
   draws. Rewrite those paragraphs so they keep what is still true (which
   operations run on the `Worker` against the real temp-dir database and take
   a few milliseconds; what `ConflictOnSave`, `LinkConflictOnSave`,
   `DeleteBlocked`, `Diagnostics`, `ReadonlyConfig`, `Empty` and
   `EmptyRecent` do; the config-reloaded path: rewrite, `reload_config` job,
   snapshot job, re-check read) and replace every `Wait(ms)` instruction with
   "wait for the tag the resulting state draws", naming, for each state, the
   tag the scenarios in `crates/fm-shoot/src/scenarios/dbmanager.rs` actually
   wait on for it. Read them there; do not invent tags. At the time of writing
   the scenarios wait on `db-list-row-<n>` (the last expected row of a loaded
   list), `db-sheet-title`, `db-sheet-settled`, `db-sheet-new`,
   `db-sheet-lookup`, `db-picker`, `db-picker-settled`, `db-notice`,
   `db-backup-line`, `db-conflict`, `db-config-missing`, `db-config-path`,
   `db-empty-recent-0`, `db-header`, `db-ref-now-author_id`,
   `db-add-link-item-0`, `db-shortcuts-popover` and `dialog-title`. Drop the
   sentence that the harness's `WaitIdle` must cover a read; say that after
   this change a `WaitFor` directly after the step that starts a read never
   sees the frame from before that step.

## Acceptance criteria

- `fm_ui::probe::frame()` exists in test and `test-support` builds, returns
  the counter `begin_frame` advances, increases by one per `begin_frame`, and
  is not rewound by `reset`. It does not exist in a build without those cfgs.
- The real `wait_for_tag` never returns `Ok` before `probe::frame()` has
  advanced past its value at the call, and each attempt calls
  `Window::refresh()` before waiting for the frame. Its failure text is still
  exactly `tag not found: <tag>`, after `limit`.
- `test_player::wait_for_tag` applies the same rule (refresh, then a frame
  begun after the call, then the tag) with the same error text.
- The two existing tests `a_click_waits_for_a_tag_that_appears_after_a_few_frames`
  and `a_tag_that_never_appears_fails_after_the_limit` pass with their
  assertions unchanged in meaning.
- Every test listed below passes, and each of the four new `fm-shoot` tests
  fails when run against the old `wait_for_tag` / `test_player::wait_for_tag`
  (check this by hand before finishing: temporarily restore the old body,
  run the test, see it fail, put the new body back; say in the handback that
  you did).
- Every scenario test (`steps_play` in each of
  `crates/fm-shoot/src/scenarios/{dbmanager,pipeline,schedule,tarpack}.rs`)
  still passes. If one fails because the stricter wait exposes a scenario
  that relied on a stale frame, do not change the scenario: report the
  scenario, the step and the tag in the handback.
- The doc changes under "Stale docs" are made; no doc in the files above
  still tells a Database Manager scenario to add `Step::Wait(ms)` or a
  `WaitIdle` before a `WaitFor`/`Click` to see a state a synchronous step
  caused.
- `cargo fmt --all --check`, `cargo clippy --workspace --exclude fm-shoot
  --all-targets -- -D warnings` and `cargo clippy -p fm-shoot --all-targets
  -- -D warnings` pass.

## Tests proving completion

New, in `crates/fm-shoot/src/tests.rs` (they drive `wait_for_tag` on a test
window as `wait_late` does today: the `Late` view calls
`probe::begin_frame()` in `render`, the clock is simulated, and each tick
advances the clock, calls `window.refresh()` and
`window.simulate_next_frame(cx)`, then `run_until_parked`). The key point for
the first three: after spawning the wait, call `vcx.run_until_parked()` once
**before** delivering any frame, so the wait's first check happens while the
previous frame's tags are the latest ones. That is where the old code
returned.

1. `a_wait_ignores_a_tag_from_the_frame_before_it`: the `late` tag is drawn
   (shown = true, one draw), then shown is set to false **without** a redraw
   (a model change no frame has shown). The wait for `late` ends in
   `Err("tag not found: late")`. Old behaviour: `Ok(())` on the first check.
2. `a_wait_for_a_drawn_tag_returns_after_a_fresh_frame`: `late` drawn and
   still shown. After the pre-poll the wait has not finished; it ends `Ok`,
   with `probe::frame()` greater than its value when the wait was spawned and
   at least one tick taken. Old behaviour: finished during the pre-poll, zero
   ticks.
3. `a_wait_resolves_a_moved_tag_where_the_latest_state_draws_it`: `Late`
   gains a horizontal offset (a shared cell, like `shown`); `late` is drawn
   at x = 0, the offset is set to 200 px without a redraw, the wait ends `Ok`
   and `probe::bounds("late")` then has origin x = 200 (the coordinates a
   `Click` would use). Old behaviour: x = 0.
4. `the_test_player_ignores_a_tag_from_the_frame_before_it`: on a
   `VisualTestContext` over the `Late` view, `late` drawn, shown set to false
   without a redraw (no `cx.notify()`), then
   `steps::test_player::wait_for_tag(vcx, "late", <a short limit, e.g. 200 ms>)`
   returns `Err("tag not found: late")`. Old behaviour: `run_until_parked`
   does not redraw a window that is not dirty, so `Ok(())`.

New, in `crates/fm-ui/src/probe.rs` `mod tests`:

5. `frame_counts_begin_frame_and_reset_does_not_rewind_it`: `frame()` grows
   by one per `begin_frame()`, and is unchanged by `reset()`.

Existing, which must stay green: every test in `crates/fm-shoot/src/tests.rs`
(notably `a_click_waits_for_a_tag_that_appears_after_a_few_frames`,
`a_tag_that_never_appears_fails_after_the_limit`,
`click_on_stale_tag_fails_the_scenario`, `steps_play_against_the_shell`), the
`steps_play` tests of every scenario module, and the probe tests in
`crates/fm-ui/src/probe.rs`.

Commands:

```sh
cargo test -p fm-shoot
cargo test -p fm-ui
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
```

The real harness needs Windows and does not run here. The proof on Windows
is the next `windows-build` CI run of the branch (the harness runs twice and
`compare-runs.ps1` compares them): `dbmanager-junction` and
`dbmanager-picker` render without a panic and identically in both runs. Say
in the handback that this check is owed to that run.

## Out of scope

- Any change to `crates/fm-shoot/src/scenarios/**` (including removing the
  now-redundant `WaitIdle` in `dbmanager-referenced-by`) and to any view.
- Changing `Step::WaitIdle`, `settle`, `Step::Wait`, `FIRST_FRAME`,
  `TAG_LIMIT` or the step player's non-wait steps.
- An "idle" detection for `Worker` or thread jobs.
- The other tools' fixture docs, whose `Step::Wait` advice still holds.
- The manual's images (M4 regenerates them from the CI run after this task).

## Risks

- **A scenario that only passed on a stale frame.** In the real harness a
  `WaitFor` whose tag the new state never draws used to pass silently and
  now fails with `tag not found`. The test player already redraws on every
  flush, so `steps_play` should have caught such a scenario; if the CI
  harness run still shows one, it is a scenario bug for the ui-implementer.
- **Picker timing.** `dbmanager-picker` is fixed only if typing into the
  search box starts the fetch synchronously, so the fresh frame no longer
  draws `db-picker-settled` (`DbmanagerModel::picker_search` calls
  `fetch_picker` directly today). If the CI run still shows it flaky, report
  it; do not change the model or the scenario here.
- **Forced redraws.** `Window::refresh()` also bypasses cached views for that
  frame; tagged elements must already sit outside `cached` views (probe
  rule), so tags are unaffected. A wait now costs at least one frame (tens of
  milliseconds per `Click`/`WaitFor`), well inside the 60 s child timeout.
- **Determinism.** Captures still happen after `settle`; more frames before
  it do not change what is captured. The CI determinism gate
  (`compare-runs.ps1`) is the check.
- **Counter per thread.** `FRAME` is thread-local and shared by every window
  on the thread; the harness has one window, and the tests above use one
  window each.
