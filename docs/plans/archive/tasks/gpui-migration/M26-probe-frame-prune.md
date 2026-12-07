# M26 — `fm_ui::probe::controls()` reflects only the latest draw, and its record stops growing

Status: done (archived). Previous status: approved 2026-12-04 (user, AskUserQuestion: "Approve (Recommended)")
Superseded in part by M27 (`M27-probe-draw-reset.md`): the `window.defer` reset and test 4.
Project: gpui-migration (explanatory tooltips)   Depends on: **gpui-migration U17** (landed, df28dda: `FmButton` wraps its element in `probe::record_control`). Blocks: gpui-migration U18, U19, U20; pipeline-dbcheck U4; dbmanager U18, U19, U20 (their tests read `probe::controls()`). No shared file with any of them; may run at the same time as any backend task that does not edit `crates/fm-ui/src/probe.rs` or `docs/manual/user-manual.md`.

## Goal

Fix the control record in `crates/fm-ui/src/probe.rs` so that:

1. its storage holds at most the controls of one draw (no growth across
   draws, no quadratic scan on every push), and
2. `controls()` returns only the controls prepainted in the **latest
   draw**, even in a test that never calls `begin_frame` (the tool view
   tests draw a view on its own, without the `Shell`).

Also rewrap one over-long line in `docs/manual/user-manual.md`.

## Context

### What is wrong (the reviewer, on U17)

U17 makes every `FmButton` call `record_control`, which records at
prepaint (`crates/fm-ui/src/widgets/button.rs`, the `record_control` call
in the button's element). In `probe.rs`, `Recorded::prepaint` does

```rust
c.retain(|(stamp, _)| *stamp >= frame);
c.push((frame, self.control.clone()));
```

Old records are dropped only when `begin_frame` has advanced `FRAME`.
Only the app's `Shell` (its tracker canvas) and fm-ui's own tests call
`begin_frame`. No tool view test (dbmanager, tarpack, schedule, pipeline)
hosts the `Shell`, so in them:

- `CONTROLS` grows by every button on every draw;
- `retain` scans the whole vector on every push (quadratic);
- `controls()` returns every control from every earlier draw, all with
  stamp `FRAME` — so the coming tests "every control drawn has a
  non-empty tooltip" would judge stale controls.

### What stays as it is

- `begin_frame` keeps its meaning for tags (`bounds`, `a11y_label`,
  `tooltip`): a tag resolves only if drawn since the last `begin_frame`.
  Do not change `BOUNDS`, `LABELS`, `TOOLTIPS` or their readers.
- The `Shell` calls `begin_frame` once per window draw, in its tracker
  canvas's prepaint, before any child is prepainted. That order holds.
- Public API: `record_control`, `controls`, `Control`, `Recorded`,
  `reset`, `begin_frame` keep their signatures. Release builds are
  unchanged (`record_control` returns the element; `begin_frame` is a
  no-op).
- `crates/fm-ui/src/widgets/` is the ui-implementer's; do not edit it.

## Decided semantics

A **draw** is one GPUI effect cycle in which at least one `Recorded`
element is prepainted. The controls of the latest draw replace those of
the previous one.

- Detect the first `Recorded::prepaint` of a draw with a thread-local
  flag (`DRAW_OPEN: Cell<bool>`). On a prepaint with the flag clear: set
  it, clear `CONTROLS`, and schedule its clearing with
  `window.defer(cx, |_, _| DRAW_OPEN.with(|f| f.set(false)))`
  (`Window::defer` runs the closure after the current effect cycle, that
  is after this draw has finished prepaint and paint). Then push the
  control. A prepaint with the flag set only pushes.
- `begin_frame` (test builds) also clears `CONTROLS`, so a draw after
  `begin_frame` that prepaints no control leaves `controls()` empty —
  the existing test `controls_follow_latest_frame` relies on that.
- `controls()` returns `CONTROLS` in prepaint order. Keep the frame
  stamp on each entry and filter on it if you like (it keeps
  "`begin_frame`, then nothing drawn" empty for free); either way the
  vector never holds more than one draw.
- `reset` clears `CONTROLS` as now (leave `DRAW_OPEN` alone; a pending
  `defer` clears it).
- No `retain` on the push path.

Known limit, written into the module docs: **without** `begin_frame`, a
draw that prepaints no control leaves the previous draw's list in place
(nothing marks that draw). A test that asserts "no controls" must call
`probe::begin_frame()` before that draw. The task plans that read
`controls()` call `probe::begin_frame()` before each draw they read
anyway, so both paths agree. Two windows drawn in the same effect cycle
on one thread count as one draw (the tool tests open one window).

If a test shows that `window.defer` does not run between two consecutive
draws (the flag stays set, so the second draw appends to the first),
stop and report to the orchestrator with the failing test; do not fall
back to a different mechanism on your own.

Update the module documentation's `record_control` bullet (currently
"`controls` lists every one drawn in the latest frame …") to state the
semantics above, including the limit.

## Affected files

- `crates/fm-ui/src/probe.rs` — `imp` (`CONTROLS`, new `DRAW_OPEN`,
  `Recorded::prepaint`, `begin_frame`, `controls`), the module docs, the
  tests module.
- `docs/manual/user-manual.md` — line 794 (the Database Manager delete
  section: "… nothing is deleted and the new impact is shown. A delete is
  one transaction, and the first write of a session") is 109 characters.
  Rewrap that paragraph to the file's usual width (lines of at most about
  76 characters, as its neighbours); no word changes.

Nothing else. `CLAUDE.md`'s probe line ("`record_control` / `controls`
list every button drawn in the latest frame") stays true.

## Tests (in `probe.rs`'s `tests` module)

Add a second test view, `Bare`, like `Frame` but **without** the tracker
canvas (it never calls `begin_frame`), drawing the three
`record_control` children `first`, `second`, `inner` when `shown`, and
only `first` otherwise. Draw it with
`cx.update(|window, cx| window.draw(cx).clear(cx))` (as
`crates/fm-ui/src/widgets/tests.rs`'s `draw_frame` does, without its
`begin_frame`), and with `window.refresh()` + `run_until_parked()`.

1. `controls_without_begin_frame_list_latest_draw`: draw `Bare` three
   times; `ids()` is exactly `["first", "second", "inner"]`.
2. `controls_without_begin_frame_follow_changes`: draw shown, then set
   `shown` false and draw; `ids()` is exactly `["first"]`.
3. `control_record_does_not_grow`: draw `Bare` 50 times; a
   `#[cfg(test)]` accessor in `imp` (e.g. `stored_controls_len()`)
   returns 3.
4. `begin_frame_then_parked_redraws_do_not_duplicate`: with `Frame`
   (tracker), call `begin_frame()`, refresh and `run_until_parked()`
   (which may draw more than once); `ids()` has no duplicates.
5. Every existing probe test passes unchanged, and so do the
   `crates/fm-ui/src/widgets/tests.rs` probe tests.

## Acceptance

- `cargo fmt --all --check`
- `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
- `cargo clippy -p fm-shoot --all-targets -- -D warnings`
- `cargo test -p fm-ui` and `cargo test --workspace` pass.
- `docs/manual/user-manual.md` line 794's paragraph rewrapped; `git diff
  --word-diff` shows no word changes.
- The run ends by handing the diff to the `reviewer`.

## Compatibility

- Tests that call `begin_frame` (the Shell's, fm-ui's) see the same
  lists as before.
- The harness (`fm-shoot`) reads tags, not `controls()`; unaffected.
- `Recorded` stays a pass-through element in every other respect
  (layout, paint, a11y).
