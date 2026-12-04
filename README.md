# FileManager

A Windows desktop app (Rust, GPUI) that hosts several independent tools:

- **Pipeline:** runs five steps over a folder. Step 4, Check database, is
  real: it checks the folder's database against the Database Manager's config,
  never changes it, and writes `database-check-report.txt` in the folder. The
  remaining steps' hooks are stubs.
- **Tar Packager:** builds `.tar`, `.tar.gz`, `.tar.zst`, and `.tar.xz`
  archives from a manifest, for extraction on a Linux target.
- **Schedule Creator:** adds a schedule text file to an XML file. UI and
  plumbing only; its parse and merge hooks are stubs.
- **Database Manager:** reads and edits a SQLite database through a config
  file. See `docs/dbmanager.md`.

Developer commands and layout are in `CLAUDE.md`.

## Running the portable exe

FileManager is a single portable `.exe`. There is no installer: download
`FileManager-<version>-x64.exe` (the CI artifact, or `target/release/filemanager.exe`
from `cargo build --release -p filemanager`), put it anywhere, and run it. GitHub downloads the
CI artifact as `FileManager-<version>-x64.exe.zip`; unzip it to get
`FileManager-<version>-x64.exe`. CI does not build the exe for now (since
2026-12-03, until layout L6 turns the CI build back on); build it with
`cargo build --release -p filemanager` on Windows. The C runtime is linked statically, so no
VC++ redistributable and no `api-ms-win-crt-*` DLLs are needed.

- **SmartScreen.** The exe is not code-signed, so Windows SmartScreen shows a
  prompt on first run. Choose "More info", then "Run anyway".
- **Where state lives.** Not beside the exe. App state is in
  `%APPDATA%\FileManager\`, one subfolder per tool. Tar Packager manifests live
  wherever you keep them: Open starts in the system's default folder, and
  Create from example's save dialog starts in the loaded manifest's folder,
  else Documents, else your home folder. The Database Manager reads its config
  from `%ProgramData%\FileManager\dbmanager.toml`.

## Extracting an archive on the target

The archive stores absolute names (`/opt/...`), so `-P` is required. Extraction
writes to the real `/`, so run it as root on the intended target only. The app
shows the exact command after a build.

```sh
tar --no-overwrite-dir -xpPf archive.tar
tar -z --no-overwrite-dir -xpPf archive.tar.gz
tar --zstd --no-overwrite-dir -xpPf archive.tar.zst
tar -J --no-overwrite-dir -xpPf archive.tar.xz
```

The full command table, flags, and archive layout are in
`docs/tarpack-manifest.md`. The manual release check is `docs/tarpack-e2e.md`.
