# Manual screenshots

`../images/*.png` are made by `filemanager-shoot`, the GPUI app's screenshot
harness. It renders the real app (fixture backends, a scripted fake
platform, no real files or dialogs) to PNG without Node or a browser.

```sh
cargo run -p fm-shoot --bin filemanager-shoot -- --out shots
# options: --only name[,name...]   --prefix <p>   --dark   render in the dark theme
```

It writes `<out>/<prefix><scenario>.png` (the scenario's name is the PNG's
stem; `--dark` adds no prefix or suffix, so pass `--prefix dark-` or a separate
`--out` folder to keep the light and dark PNGs apart) and prints `ok <name>` or `FAIL <name>: <reason>` per scenario; it exits
non-zero if any scenario failed. Scenarios live in
`crates/fm-shoot/src/scenarios/`; the API is documented in
`crates/fm-shoot/src/lib.rs`.

- It needs Windows: GPUI renders to an image only on the Windows (and macOS)
  renderers, and the harness refuses to run at a display scale other than 100%
  (the PNG would have the wrong size).
- It is a dev-profile build, and the harness (the `fm-shoot` crate, which turns
  on the app's `test-support` feature) is never in the release exe; CI checks that
  `target\release\filemanager-shoot.exe` does not exist.
- The display must be larger than the biggest scenario (1366x800 client area;
  CI sets at least 1600x900). The harness fails a scenario whose window comes
  out smaller than requested, and it parks the real mouse cursor outside the
  window, so do not move the mouse during a local run.
- CI (the `windows-build` job) runs it twice into `shots/run1` and `shots/run2`, compares
  the PNGs into `shots/determinism.txt` (`compare-runs.ps1`: a size change or
  more than 16 differing pixels in an image fails; 1-16 pixels is reported),
  and uploads `shots/` as the `screenshots` artifact.
- `filemanager-shoot --compare <old-dir> <new-dir> <out-dir>` writes one PNG per
  image with the old one beside the new one. CI uses it to build
  `shots/side-by-side/` (the PNGs committed at the PR's base against the
  harness's output) for the human's review.
- `filemanager-shoot --check-manual docs/manual` checks that every image the
  manual references has a scenario and that no PNG in `images/` is unused. It
  needs no window, and CI's `linux` job runs it.
