# M27 — the probe's draw flag is cleared even when the window closes; a real test of `begin_frame` + bare redraws

Status: done (archived). Previous status: approved 2026-12-04 (user, AskUserQuestion: "Approve (Recommended)")
Project: gpui-migration (explanatory tooltips)   Depends on: **gpui-migration M26** (landed, 85c38b1). Blocks nothing; the view tasks that read `probe::controls()` (U18–U20, pipeline-dbcheck U4, dbmanager U18–U20) may run before or after it. No shared file with any of them; may run at the same time as any task that does not edit `crates/fm-ui/src/probe.rs`.

## Goal

Two fixes in `crates/fm-ui/src/probe.rs`, nothing else:

1. The flag that marks "a control was already prepainted in this draw"
   (`DRAW_OPEN`) must be cleared at the end of the effect cycle **even if
   the window that drew was closed in that cycle**.
2. Replace the test `begin_frame_then_parked_redraws_do_not_duplicate`
   with one that actually exercises the path the view tests use:
   `begin_frame()` once, then a view with no tracker drawn several times.

## Context: how the control record works now (M26)

In `crates/fm-ui/src/probe.rs`, module `imp` (test and `test-support`
builds only):

- `CONTROLS: RefCell<Vec<(u64, Control)>>` holds `(frame stamp, control)`
  in prepaint order; `controls()` returns those whose stamp equals the
  current `FRAME`.
- `DRAW_OPEN: Cell<bool>` is thread-local. In `Recorded::prepaint`, when
  the flag was clear, the code sets it, clears `CONTROLS`, and schedules
  the flag's clearing:

  ```rust
  if !DRAW_OPEN.with(|f| f.replace(true)) {
      CONTROLS.with(|c| c.borrow_mut().clear());
      window.defer(cx, |_, _| DRAW_OPEN.with(|f| f.set(false)));
  }
  CONTROLS.with(|c| c.borrow_mut().push((frame, self.control.clone())));
  ```

- `begin_frame()` bumps `FRAME` and clears `CONTROLS`. `reset()` clears
  every record but leaves `DRAW_OPEN` alone.

Decided semantics (unchanged by this task): a **draw** is one GPUI
effect cycle in which at least one `Recorded` element is prepainted; the
controls of the latest draw replace those of the previous one. Without
`begin_frame`, a draw that prepaints no control leaves the previous list
in place (documented limit). Two windows drawn in one effect cycle on a
thread count as one draw.

### Finding 1: the reset depends on the window

`Window::defer` (gpui-pre 0.3.12, `src/window.rs`) is

```rust
cx.defer(move |cx| { handle.update(cx, |_, window, cx| f(window, cx)).ok(); });
```

If the window is removed in the same effect cycle as its draw (for
example `window.remove_window()` after `window.draw(cx)`, or a close
request handled in that cycle), `handle.update` fails, the closure is
dropped unrun, and `DRAW_OPEN` stays `true` on that thread for good.
From then on no prepaint clears `CONTROLS`: it grows again by every
control of every draw and `controls()` returns stale controls.

### Finding 2: the duplicate test proves nothing about M26

`begin_frame_then_parked_redraws_do_not_duplicate` uses `Frame`, whose
tracker canvas calls `begin_frame()` on every draw, so it would pass
without M26. The view tests call `begin_frame()` once and then draw a
view that has no tracker; that is the path to test.

## Changes

### `Recorded::prepaint`

Schedule the clearing on the **app**, not the window:

```rust
cx.defer(|_| DRAW_OPEN.with(|f| f.set(false)));
```

(`App::defer` pushes an `Effect::Defer` that runs at the end of the
current effect cycle regardless of any window.) Everything else in
`prepaint` stays as it is. `window` is still used by the inner
`prepaint` call, so no parameter becomes unused.

Do not add a fallback that clears `DRAW_OPEN` elsewhere (in `reset`,
`begin_frame` or `controls`): one mechanism. If the new test below shows
that `App::defer` is also skipped when the window is removed, stop and
report to the orchestrator with the failing test; do not pick another
mechanism on your own.

### Module docs

In the `record_control` bullet, "a deferred callback re-arms that at the
end of the cycle" becomes a statement that the callback is deferred on
the app, so it runs even if the window closed in that cycle. No other
doc change.

### Tests (in `probe.rs`'s `tests` module)

The module already has `Bare` (no tracker; draws `record_control`
children `first`, `second`, `inner` when `shown`, only `first`
otherwise), `open_bare(cx)` (calls `reset()`, opens a `Bare` window,
returns `(shown, vcx)`), `draw_bare(vcx)` (refresh, `window.draw(cx).clear(cx)`,
then `run_until_parked`) and `ids()`.

1. **Replace** `begin_frame_then_parked_redraws_do_not_duplicate` (keep
   the name) with a `Bare` version: `open_bare`, call `begin_frame()`
   once, then three times `vcx.update(|window, _| window.refresh());
   vcx.run_until_parked();`. Assert `ids()` is exactly
   `["first", "second", "inner"]` (only the latest draw, no duplicates).
   Then set `shown` to `false`, refresh and `run_until_parked()` once
   more, and assert `ids()` is exactly `["first"]`. Do not call
   `begin_frame()` between the draws. (Without M26 this test fails: the
   record would hold every draw with the same stamp.)
2. **New** `draw_flag_clears_when_window_closes_in_its_draw_cycle`:
   open a `Bare` window with `open_bare`; in **one**
   `vcx.update(|window, cx| { window.refresh(); window.draw(cx).clear(cx); window.remove_window(); })`
   draw it and remove it in the same cycle; `run_until_parked()` on the
   test context. Then open a second `Bare` window on the same
   `TestAppContext` (with its own `shown` set to `false` before the draw,
   or add an `open_bare`-like helper that takes the initial `shown`
   value without calling `reset()`), draw it with `draw_bare`, and
   assert `ids()` is exactly `["first"]` and
   `imp::stored_controls_len()` is 1. With the old `window.defer` this
   fails (the second draw appends to the first: four entries).
   Feasibility: `Window::remove_window` exists in gpui-pre 0.3.12 and the
   test platform is headless; if removing the window inside the update
   panics or the test platform cannot express a same-cycle close, report
   that to the orchestrator with what you tried instead of dropping the
   test.
3. Every other probe test passes unchanged, and so do the
   `crates/fm-ui/src/widgets/tests.rs` probe tests.

## Affected files

- `crates/fm-ui/src/probe.rs` only (the `defer` call in
  `Recorded::prepaint`, the module docs' `record_control` bullet, the
  tests module). No public API change; release builds unchanged.

## Acceptance

- `cargo fmt --all --check`
- `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
- `cargo clippy -p fm-shoot --all-targets -- -D warnings`
- `cargo test -p fm-ui` and `cargo test --workspace` pass.
- `git diff --stat` lists only `crates/fm-ui/src/probe.rs`.
- The run ends by handing the diff to the `reviewer`.

## Compatibility

- Tests that call `begin_frame` (the Shell's, fm-ui's) and the tool view
  tests see the same lists as after M26.
- The harness (`fm-shoot`) reads tags, not `controls()`; unaffected.
