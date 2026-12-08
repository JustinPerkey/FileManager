# FileManager user manual

FileManager is a Windows desktop app that holds four tools:

- **[Tar Packager](#tar-packager)**: builds a Linux tar archive from Windows
  files, with the paths, permissions and owners that a manifest file lists.
- **[Schedule Creator](#schedule-creator)**: reads a schedule from a text file
  and adds it to an existing XML file.
- **[Pipeline](#pipeline)**: runs a fixed series of steps over every subfolder
  of a folder you choose.
- **[Database Manager](#database-manager)**: browses and edits a SQLite
  database, within the limits of a configuration file an administrator
  deploys.

> **Development status.** The Tar Packager is complete. The Database Manager
> is complete. The Schedule Creator
> has a finished interface, but the work behind it is not written yet: in this
> build, **Add to XML** reports *"Reading schedule files is not implemented
> yet"*. The Pipeline's step 4, **Check database**, is written, but a step
> runs only after every step before it has passed; its other four steps have a
> finished interface but are not written yet and report *"Not implemented"*, so
> in this build step 4 stays **Waiting**. Nothing is changed on disk by a step
> that is not implemented. Each section below says what you will see.

## Contents

1. [Getting started](#getting-started)
2. [Tar Packager](#tar-packager)
   - [Opening a manifest](#opening-a-manifest)
   - [The file list](#the-file-list)
   - [Choosing the Windows files](#choosing-the-windows-files)
   - [Choosing the output file and format](#choosing-the-output-file-and-format)
   - [Creating the archive](#creating-the-archive)
   - [The build result](#the-build-result)
   - [Partial archives](#partial-archives)
   - [When the manifest has errors](#when-the-manifest-has-errors)
   - [Other messages](#other-messages)
   - [Extracting the archive on the Linux target](#extracting-the-archive-on-the-linux-target)
   - [Writing a manifest](#writing-a-manifest)
   - [What the app remembers](#what-the-app-remembers)
   - [Keyboard shortcuts](#keyboard-shortcuts)
   - [Developer mode](#developer-mode)
3. [Schedule Creator](#schedule-creator)
4. [Pipeline](#pipeline)
5. [Database Manager](#database-manager)
   - [Opening a database](#opening-a-database)
   - [The configuration](#the-configuration)
   - [Tables and objects](#tables-and-objects)
   - [Editing an object](#editing-an-object)
   - [Links](#links)
   - [Saving, conflicts and the backup](#saving-conflicts-and-the-backup)
   - [Deleting an object](#deleting-an-object)
   - [Unsaved changes](#unsaved-changes)
   - [Keyboard shortcuts](#keyboard-shortcuts-1)
6. [Entering paths](#entering-paths)
7. [Accessibility](#accessibility)
8. [Troubleshooting](#troubleshooting)

---

## Getting started

### Requirements

- Windows 10 or 11, 64-bit.

### Installing and starting

FileManager is a single portable program, `FileManager-<version>-x64.exe`.
There is no installer.

1. Copy the `.exe` to any folder, for example `C:\Tools\FileManager\`.
2. Double-click it.

To remove the app, delete the `.exe`.

### The window

![The FileManager window, showing the Pipeline tool](images/pipeline-empty.png)

The list on the left holds the four tools. Click a tool's name, or move to the
list with **Tab** and use the **Up** and **Down** arrow keys, to switch tools.
The app opens on the Pipeline.

Hover over a tool's name or any button to see what it does. When a button is
unavailable, its tooltip also says why.

You can switch tools at any time. The files and folders you chose in a tool
stay chosen when you come back; messages and results shown on screen are
cleared.

---

## Tar Packager

The Tar Packager builds a `.tar` archive, optionally compressed, for a Linux
machine. A **manifest** lists every file that belongs in the package, where it
goes on the Linux machine, and its permissions and owner. You choose the
actual Windows file for each entry, then click **Create archive**.

A typical session:

1. Open the manifest.
2. Drop the build output folder on the window to fill in the files.
3. Choose where to save the archive.
4. Click **Create archive**, then check the result.

### Opening a manifest

![The Tar Packager with no manifest open](images/tarpack-empty.png)

When no manifest is open:

- **Open manifest…** (**Ctrl+O**) opens a `.toml` manifest.
- **Create from example…** saves a commented example manifest at a location
  you choose and opens it. Use it as the start of a new manifest; see
  [Writing a manifest](#writing-a-manifest). It never replaces an existing
  file. Choose a new name if one is already there.

Once a manifest is open, its name and full path appear at the top, with these
buttons:

| Button | What it does |
| --- | --- |
| **Open…** | Opens another manifest (**Ctrl+O**). |
| **Recent** | Lists manifests you opened before. Pick one to open it. |
| **Reload** | Reads the manifest again from disk (**F5** or **Ctrl+R**). Use it after you edit the manifest. |
| **Keyboard shortcuts** | Lists the shortcuts. See [Keyboard shortcuts](#keyboard-shortcuts). |

![The Recent menu](images/tarpack-recent.png)

When you start the app, the Tar Packager reopens the last manifest you used.

### The file list

![A manifest open, with no files chosen yet](images/tarpack-loaded.png)

The line above the table sums up the list, for example *"0 of 5 files ready ·
1 file converts line endings to LF"*. The table has one row per file in the
manifest:

| Column | Meaning |
| --- | --- |
| **Status** | **Ready**: a file is chosen and found. **Not assigned**: no file chosen yet. **Missing**: the chosen file is no longer on disk. |
| **File** | The file name the manifest expects. **CRLF → LF** means Windows line endings in this file are turned into Linux line endings in the archive. |
| **Windows location** | The file you chose. A long path is shortened in the middle; hover over it to see the whole path. |
| **Linux target** | The full path the file gets inside the archive and on the Linux machine. |
| **Mode** | Its permissions, as letters (`rwxr-xr-x`) and as octal digits (`0755`). |
| **Owner** | Its owner and group (`root:root`). |
| **Actions** | **Browse…** chooses the file. **Clear** forgets the chosen file. Clear never deletes anything. |

In a narrow window the table keeps its columns and scrolls sideways.

### Choosing the Windows files

You can choose files in two ways, and mix them.

**Drop files or folders on the window.** Drag files, or the folder that holds
them, from File Explorer onto the app. While you drag, the window shows where
the files will go:

![Dragging a folder over the window](images/tarpack-drag.png)

The app matches each dropped file to a manifest entry by file name. Upper and
lower case are treated alike. A dropped folder is searched, with its
subfolders, up to eight levels deep. Shortcuts and links are not followed.
Items whose names are not valid Unicode cannot be dropped; FileManager says so.
Rename them, or use **Browse…**, which handles them.

After the drop, a summary says what happened:

![The result of a drop: three files matched, one not in the manifest](images/tarpack-dropped.png)

| Line | Meaning |
| --- | --- |
| *N matched* | These files were assigned to their rows. |
| *not in the manifest* | A dropped file whose name is not in the manifest. It is ignored. |
| *already assigned, left unchanged* | The row already had a file that is Ready. **A drop never replaces a file you already chose.** Use Browse… or Clear first to change it. |
| *ambiguous, not assigned* | Two files with the same name were dropped, or two entries expect the same name. Nothing was assigned. Use **Browse…** on those rows. |
| *folders with nothing to match* | A dropped folder held no file the manifest lists. |
| *links not followed* | A shortcut, symbolic link or junction was dropped. Drop the real file or folder instead. |
| *no longer found* / *could not be read* | The file disappeared or Windows refused access to it. |
| *unsupported characters in its path* | The path contains characters Windows allows but the app cannot store. Rename the file or its folder. |

Click **Full paths** to see the complete paths. Close the summary with **×**
or **Esc**.

**Browse for one file.** Click **Browse…** on a row (or focus the row and press
**Enter**) and pick the file. Use this to replace a file, or for rows a drop
reported as ambiguous.

**Clear** (or **Delete** on a focused row) forgets the row's file. The file on
disk is not touched.

### Choosing the output file and format

The bar at the bottom of the tool holds the build settings:

![The build bar: output path, format, and Create archive](images/tarpack-buildbar.png)

- **Output** and **Choose…**: where to save the archive. The Save dialog
  suggests the name from the manifest (`output_name`), or the last location you
  used for this manifest.
- **Format**: the archive type.

| Format | Extension | Notes |
| --- | --- | --- |
| tar | `.tar` | No compression. |
| gzip | `.tar.gz` | Widely supported. |
| zstd | `.tar.zst` | **Recommended** for the target: smallest decompression time. Needs GNU tar 1.31 or newer and `zstd` on the target. |
| xz | `.tar.xz` | Smallest files; slowest to unpack. |

Changing the format changes the output file's extension to match. If you type
a file name in the Save dialog that ends in another archive extension, the
format follows the name.

### Creating the archive

When everything is ready, **Create archive** (**Ctrl+Enter**) turns blue:

![Every file ready and an output chosen](images/tarpack-ready.png)

If it is grey, the text next to it says what is missing:

| Message | What to do |
| --- | --- |
| *Open a manifest first* | Open a manifest. |
| *Add at least one file to build an archive* | Choose at least one Windows file. |
| *Choose where to save the archive* | Click **Choose…** next to Output. |
| *N chosen files are missing from disk* | A chosen file was moved or deleted. Browse for it again, or Clear it. |
| *No files can be built until the manifest errors are fixed* | See [When the manifest has errors](#when-the-manifest-has-errors). |
| *This manifest lists no files* | Add a `[[file]]` entry to the manifest, then Reload. |

While the archive is written, a progress bar shows the step and the current
file. There are two steps: **writing** the archive, then **verifying** it by
reading it back. Every control is locked until both are done.

![Creating the archive: step 1 of 2, writing](images/tarpack-building.png)

The archive is written to a temporary file first. It is saved under the chosen
name only after it passes verification, so a failed build never leaves a
broken archive behind.

**If the output file already exists,** the app asks before replacing it:

![Confirmation before replacing an existing archive](images/tarpack-replace.png)

Click **Replace** to overwrite it, or **Cancel** to keep it and choose another
name.

### The build result

![The build result after a successful build](images/tarpack-result.png)

The result shows:

- the archive's name and full path;
- the format, the number of files and folders, and the size, compressed and
  uncompressed;
- the archive's **SHA-256** checksum, with **Copy**. Compare it on the target
  with `sha256sum <file>` to make sure the file arrived intact;
- **Line endings converted**: how many Windows line endings were changed in
  each file marked CRLF → LF;
- **Show in folder**: opens File Explorer with the archive selected.

Close the result with **×** or **Esc**. It also goes away when you reload the
manifest.

### Partial archives

You do not have to choose every file. Rows with no file are left out of the
archive. The build bar warns you before you build:

![A partial archive: two files have no Windows file](images/tarpack-partial.png)

The result names the files that were not included, and offers **Copy report**
to copy the full report as text:

![The result of a partial build](images/tarpack-result-partial.png)

A **Missing** file is different: if a file you chose has disappeared, the
build is blocked, so a file is never left out by accident. Browse for it again
or clear it.

![A chosen file that is missing from disk blocks the build](images/tarpack-missing.png)

### When the manifest has errors

The manifest is checked every time it is opened or reloaded. Problems appear
in a red box above the file list, each with its line and column in the
manifest (`35:7` is line 35, column 7):

![A manifest with errors in one file entry, and one warning](images/tarpack-errors.png)

- **Errors in one file entry** take only that file out of the list and the
  archive. You can still build the other files. The build bar says how many
  files will be left out, and the build result lists the errors again.
- **Errors in the manifest as a whole** (for example a misspelt section name,
  or a problem in `[defaults]`) hide every file, because none of them can be
  trusted. Nothing can be built until they are fixed.

  ![A manifest-level error hides every file](images/tarpack-withheld.png)

- **Warnings** (the yellow line) never block a build. Click to expand them.
  For example, two entries whose file names differ only in case cannot be
  told apart by a drop, so you choose their files with Browse….

**Show errors** (**F8**) jumps to the error list. **Hide errors** collapses it.

To fix errors, edit the manifest in any text editor, save it, then click
**Reload**. The full list of rules and messages is in the
[manifest reference](../tarpack-manifest.md#diagnostics).

### Other messages

**The manifest changed on disk.** The app watches the open manifest. When it is
saved by another program, a yellow banner appears. Click **Reload** to read the
new version. A build started from the old version is refused until you reload.

![The manifest changed on disk](images/tarpack-changed.png)

**Errors from an action** appear in a red banner at the top of the tool. Click
**Details** for the technical message, or **×** to close it. Common ones:

| Message | Meaning |
| --- | --- |
| *… is no longer at its assigned location.* | A chosen file was moved or deleted after you chose it. |
| *… changed while the archive was being written. Nothing was saved.* | A file was being modified during the build. Try again. |
| *The archive failed its check after writing, so it was not saved.* | Verification failed. Any existing file was left unchanged. Try again. |
| *The manifest could not be read.* | The manifest was moved, deleted, or is locked. |

**Information banners** (blue) report something the app could not remember or
restore, for example a recent manifest that no longer exists. Close them with
**×**.

### Extracting the archive on the Linux target

Files are stored in the archive with **absolute paths**
(`/opt/gateway/bin/gateway`). Copy the archive to the Linux machine, then, as
root, in the folder that holds it:

```sh
tar --no-overwrite-dir -xpPf archive.tar                # .tar
tar -z --no-overwrite-dir -xpPf archive.tar.gz          # .tar.gz
tar --zstd --no-overwrite-dir -xpPf archive.tar.zst     # .tar.zst
tar -J --no-overwrite-dir -xpPf archive.tar.xz          # .tar.xz
```

- `-P` is **required**. Without it, tar strips the leading `/` and unpacks
  everything below the current folder instead.
- `-p` applies the permissions, and as root also the owners.
- `--no-overwrite-dir` keeps the permissions of folders that already exist,
  such as `/etc`.

To list the contents without extracting, replace `-xpPf` with `-tvPf`.

### Writing a manifest

A manifest is a text file in [TOML](https://toml.io) format. Start from
**Create from example…**, which produces this:

```toml
version = 1
name = "Gateway deploy"
output_name = "gateway.tar.zst"

[defaults]
mode = "0644"
dir_mode = "0755"
uid = 0
gid = 0
uname = "root"
gname = "root"

[[file]]
id = "gateway-bin"
source = "gateway"
dir = "/opt/gateway/bin"
mode = "0755"

[[file]]
id = "gateway-conf"
source = "gateway.conf"
dir = "/etc/gateway"
mode = "0640"
gname = "gateway"
gid = 990

[[file]]
id = "gateway-start"
source = "start.sh"
dir = "/opt/gateway/bin"
mode = "0755"
normalize_eol = true
```

- `name` is shown at the top of the tool. `output_name` is the suggested file
  name when saving, and its extension picks the default format.
- `[defaults]` sets the permissions and owner every file gets unless it says
  otherwise. `dir_mode` is used for the folders the archive creates.
- Each `[[file]]` block is one row:
  - `id`: a unique key. The app remembers the chosen Windows file against it,
    so keep it stable.
  - `source`: the Windows file name to expect. Drops are matched on it.
  - `dir`: the Linux folder the file goes into. Must start with `/`.
  - `name` (optional): a different file name inside the archive.
  - `mode`, `uid`, `gid`, `uname`, `gname` (optional): override the defaults.
  - `normalize_eol = true` (optional): turn Windows line endings (CRLF) into
    Linux ones (LF). Use it for shell scripts and config files edited on
    Windows. Leave it off for binaries.

The complete reference, with every rule and error message, is
[tarpack-manifest.md](../tarpack-manifest.md).

### What the app remembers

For each manifest, the app remembers the Windows file chosen for each entry,
the last output path, and the last format. They come back when you open the
manifest again. The memory is tied to the manifest's location: if you move or
rename the manifest file, it starts fresh.

### Keyboard shortcuts

Click **Keyboard shortcuts** to see this list in the app.

![The keyboard shortcuts list](images/tarpack-shortcuts.png)

| Keys | Action | Active when |
| --- | --- | --- |
| **Ctrl+O** | Open manifest… | Always |
| **F5** or **Ctrl+R** | Reload manifest | A manifest is open |
| **Ctrl+Enter** | Create archive | The archive can be built |
| **F8** | Show errors | The manifest has errors |
| **Up** / **Down** | Move between files | Focus is in the table |
| **Enter** | Browse… for the focused file | A file row is focused |
| **Delete** | Clear the focused file | The row has a file assigned |
| **Esc** | Dismiss the drop or build result | A result is showing |

### Developer mode

Developer mode is meant for the people who maintain manifests. Press
**Ctrl+Alt+Shift+D** to turn it on or off. It is always off when the app
starts.

In developer mode:

- **Edit in editor** (**Ctrl+E**) opens the manifest in its default editor.

  ![The Edit in editor button in developer mode](images/tarpack-dev.png)

- The build result also shows the exact **extraction command** for the
  archive, with **Copy**:

  ![The build result in developer mode, with the extraction command](images/tarpack-dev-result.png)

---

## Schedule Creator

The Schedule Creator reads a schedule from a text file and adds it to an
existing XML file. It saves a backup of the XML file before changing it.

> **In this build** the reading and merging are not implemented yet. After you
> confirm, the app reports *"Reading schedule files is not implemented yet.
> Nothing was changed."* No backup is made and the XML file is not touched.

![The Schedule Creator](images/schedule-empty.png)

### 1. Choose the two files

For **Schedule file** and **XML file to update**, either:

- type or paste the path in the field (see [Entering paths](#entering-paths)),
- click **Browse…**, or
- drop the files on the window. A file ending in `.xml` becomes the XML file;
  any other file becomes the schedule file. You can drop both at once. If you
  drop two files of the same kind, nothing changes and the app says so.

A path that cannot be used is outlined in red, with the reason under it, and
**Add to XML…** stays disabled until it is fixed:

![A relative path is rejected](images/schedule-bad.png)

The files must be full paths to existing files saved as UTF-8 text.

### 2. Add to XML

When both files are set, click **Add to XML…**.

![Both files chosen](images/schedule-ready.png)

A confirmation names both files. Click **Update** to go ahead, or **Cancel**.

![Confirming the update](images/schedule-confirm.png)

If you already added this schedule to this XML file during this session, the
confirmation warns you that adding it again may duplicate its entries.

When you click **Update**, the app:

1. reads the schedule file as it is now;
2. reads the XML file and adds the schedule to it;
3. saves a copy of the original XML next to it, for example
   `schedule.xml.bak` (or `schedule.xml.bak.1`, `schedule.xml.bak.2`, … if
   that name is taken: an existing backup is never replaced);
4. replaces the XML file in a single step, so it is never left half-written.

If any step fails, nothing is written, and a red banner says why. A problem in
the schedule file names its line number. In this build, the banner reads:

![The current result: reading schedule files is not implemented yet](images/schedule-notimpl.png)

Once implemented, a successful update shows *"Added N entries to
schedule.xml."* with the path of the backup.

**Notes**

- If you change either file between confirming and the update starting, the
  update is refused with *"The chosen files changed after you confirmed"* and
  nothing is written.
- The updated XML file is a new file: special Windows permissions or
  attributes set on the old file are not carried over. If the XML file was a
  link, it is replaced by a normal file.

---

## Pipeline

The Pipeline runs a fixed sequence of five steps over a folder. Each
subfolder directly inside it is one unit of work, for example one delivery.

| # | Step | What it does | Asks first |
| --- | --- | --- | --- |
| 1 | **Check required files** | Checks that every subfolder has the files it needs. Nothing is changed. | No |
| 2 | **Run batch files** | Runs the batch file in each subfolder and reports the ones that fail. | Yes |
| 3 | **Schedule** | Runs the schedule step for each subfolder. It may update files. | Yes |
| 4 | **Check database** | Checks the database in the folder against the Database Manager's limits. Nothing in the database is changed. | No |
| 5 | **Pack archives** | Packs each subfolder into a tar archive. | Yes |

> **In this build** steps 1, 2, 3 and 5 are not implemented. Running step 1
> shows **Not implemented** and *"This step is not implemented yet."* Because
> step 1 never passes, the steps after it stay **Waiting**. Nothing is changed
> on disk.

**Check database** looks for the one database file directly in the folder you
chose (a file ending in `.db`, `.sqlite`, `.sqlite3` or `.db3`; subfolders are
not searched) and checks every row of every table the Database Manager's
configuration lists against that configuration's limits, including links to
rows that do not exist. It never changes the database. If it finds problems, the
step shows the first 10 and how many more are not shown; the full list is in
the file `database-check-report.txt`, which the step writes in the folder you
chose (a report from an earlier run is replaced). **Open report**
opens that file in your default program, and **Show in folder** opens Explorer
with it selected. Fix the rows in the Database Manager, then run the step again.
The step cannot check, and says so, if the folder has no database or more than
one, if the file is not a SQLite database or is damaged, if its name is not
valid Unicode, if it is gone from the folder, or if the Database Manager's
configuration is missing or unusable. If another program, such as the
Database Manager, has the database in use, the step stops without checking:
run it again when the database is free. If
the folder already holds a different file or folder named
`database-check-report.txt`, or the report cannot be written there, the step
does not pass.

![Check database found three problems and wrote its report](images/pipeline-dbcheck.png)

![Ten problems listed, the rest counted and in the report](images/pipeline-dbcheck-many.png)

![The report could not be written, so the step does not pass](images/pipeline-dbcheck-noreport.png)

### 1. Choose the folder

Type or paste the folder's path, or click **Browse…**. The number of
subfolders appears under the field.

![A folder chosen: 12 subfolders](images/pipeline-chosen.png)

A path that is not a folder, is not a full path, or cannot be read, is
outlined in red with the reason, and nothing can run:

![A folder that does not exist](images/pipeline-bad.png)

Choosing another folder forgets every step's result.

### 2. Run the steps

The steps must pass **in order**. A step's **Run** button is enabled only when
every step before it has passed; until then it shows **Waiting** and *"Runs
after … passes."*

- **Run next: <step>** runs the first step that has not passed yet. Press it
  repeatedly to walk through the whole process. When every step has passed it
  is disabled and says *"All steps passed."*
- **Run** on a step runs that step only. Running a step again (for example
  after fixing a subfolder) also clears the results of every later step, which
  then have to run again.
- **Run all…** runs every step from the first, in order, and stops at the
  first step that does not pass.

Steps that can change files (2, 3 and 5) ask for confirmation first, naming
the folder. **Run all…** asks once, listing everything that will happen,
including that Check database writes `database-check-report.txt` in the
folder:

![Confirming Run all](images/pipeline-runall.png)

While a step runs, its status shows **Running…** and the folder field and
every button are locked. You can switch to another tool; when you come back,
the Pipeline shows the step still running. **Run all** does not start further
steps after you leave the Pipeline.

![A step running](images/pipeline-running.png)

### 3. Read the results

Each step shows its last result:

| Status | Meaning |
| --- | --- |
| **Not run** | The step can run but has not yet. |
| **Waiting** | An earlier step has not passed. |
| **Running…** | The step is running now. |
| **Passed** | The step finished and found no problems. Its summary appears under it, for example *"12 folders checked"*. |
| **N problems** | The step finished but found problems. Each one is listed with the subfolder it concerns. Fix them and run the step again. |
| **Failed** | The step stopped before it finished. Click **Details** for the reason. |
| **Not implemented** | The step is not written yet (this build). |

![Step 1 in this build: Not implemented](images/pipeline-ran.png)

---

## Database Manager

The Database Manager reads and edits a SQLite database: you browse its tables,
open an object (a row), change it and save. What you may change is decided by
one configuration file for the whole app, which an administrator deploys; see
[The configuration](#the-configuration). It never creates a database file, and
it works on one database at a time.

### Opening a database

With no database open, the tool shows a list of **Recent** databases (the ten most
recent). The start page says *"Open a SQLite database file, or drop one on the
window."*

![Nothing open: the start page with two recent databases and the config line](images/dbmanager-empty.png)

- **Open database…** (**Ctrl+O**) shows the file dialog, set to SQLite
  databases (`.db`, `.sqlite`, `.sqlite3`, `.db3`), with **All files** as
  the other choice.
- Drop **one** database file on the window. Dropping several items, or a
  `.toml` file, is refused with the reason and nothing changes. If an item's
  name is not valid Unicode, FileManager says it cannot be dropped; use
  **Open database…** for it.
- Click a database under **Recent** to open it again.

The most recent database opens again when the app starts. If it has been
moved, deleted or is damaged, the app starts empty and says which database
could not be opened and why. A database that fails to open leaves the one you
had open.

**Reload** (**F5** or **Ctrl+R**) reads the config and the database again.
**Close database** closes the database and keeps the config.

### The configuration

One file decides what is editable, read-only or hidden, and gives the labels,
limits and durations. It is at
`%ProgramData%\FileManager\dbmanager.toml` (normally
`C:\ProgramData\FileManager\dbmanager.toml`). You do not choose it, and the app
never changes it. An administrator deploys it: put the file there, readable by
every account that runs FileManager. Its format is in the
[config reference](../dbmanager-config.md).

- **No config file:** everything is editable, except what a database never
  allows (keys, generated, BLOB, untyped and composite-reference columns), and
  the header says no config is in use.
- **A config that cannot be used** (a syntax error, an unsupported version, or
  a file that cannot be read): everything is **read-only**, and the reason is
  shown.
- **Problems in the config** (an unknown key, a bad value, a name the database
  does not have) are listed as errors and warnings; press **F8** to see them.
  An entry with an error is read-only.
- **Changes are picked up automatically.** When the config file is saved, the
  app reloads it within a moment. Edits you have not saved stay in the form and
  are checked again under the new rules; an edit to a field that is no longer
  editable is removed, and the notice lists it. If you press **Save** with
  changes prepared under the old rules, the save is refused once ("The config
  changed while you were editing and was reloaded. Nothing was saved."); check
  your changes and save again.
- Anything the config does not mention is editable. **New** is on by default;
  **Delete** is off unless a table sets `allow_delete = true`. A config can
  also make everything read-only unless stated.
- A table marked **pickable** is not in the list of tables. It appears in the
  pickers of fields that refer to it, and you can open it from a link, but it
  is read-only.

![A database open with no config file: the header says "No config file"](images/dbmanager-no-config.png)

![A config with a syntax error: everything is read-only](images/dbmanager-readonly-config.png)

![The config problems panel, with one error and one warning](images/dbmanager-diagnostics.png)

![After the config was reloaded: edits that no longer apply were removed](images/dbmanager-config-reloaded.png)

A database file or folder that is read-only (a read-only file, a locked-down
folder) can be browsed only; the tool says why.

**Developer mode** (**Ctrl+Alt+Shift+D**) adds **Edit config** (**Ctrl+E**).
It opens the config file in your default editor, first creating a commented
starter file if there is none (it never replaces an existing file; the starter
changes nothing until you edit it). If your account may not write in
`%ProgramData%\FileManager\`, ask an administrator to create the file.

![Developer mode: Edit config, and the notice that a starter config was created](images/dbmanager-edit-config.png)

### Tables and objects

The window shows up to three panes by its width: **Tables** (the tables the
config lists), the **objects** of the chosen table, and the **sheet** of the
chosen object. In a narrower window, fewer panes are shown at once and you move
between them. **F6** and **Shift+F6** move between the panes; **Alt+Left** and
**Alt+Right** go back and forward through the places you have been (they also
work as the **Back** and **Forward** buttons).

![The three panes: the tables, the objects of Authors, and no object open](images/dbmanager-tables.png)

![A narrow window shows one pane: the sheet, with Back](images/dbmanager-narrow.png)

- Choose a table to list its objects, 25 to a page, with **Previous page** and
  **Next page**. **Ctrl+F** goes to the search box; the list shows only matches
  and says *"No objects match …"* when there are none.
- Hover over a table in **Tables** to read its description, when the config
  gives one.
- A many-to-many table whose links carry data of their own (in the example,
  `contribution`, with a role and a position) is listed too, read-only: each of
  its objects shows the two objects it links, and you can follow either. Change
  those links from either side, under **Linked objects**. Its objects are named
  after the two objects they link, for example *The Quiet Harbour · Okafor,
  Tomas*, and its search finds either name. A many-to-many table with nothing
  but the two links (`book_genre`) is not listed.
- Choose an object to open its sheet: one row per field, with the field's help,
  its limits when you can edit it, and a note on a field that is read-only or
  can only be set when the object is created. A field whose label is underlined with dashes has more
  help: hover the label, or move to the field with **Tab**, to read it.
- A field that refers to another object shows that object's name, and you can
  follow it to open it.
- **Linked objects** shows what is connected to this object: objects that refer
  to it, grouped by table and field (for example *book · via Author · 2*; open
  a group to see them, a page at a time; such a group is changed on the other
  object's sheet), and many-to-many links; see [Links](#links).

![The sheet of the book "The Quiet Harbour", from the title down to the price, with links, a choice, read-only fields and an In print checkbox](images/dbmanager-object.png)

![The same book in the two-pane layout](images/dbmanager-object-two-pane.png)

![A lookup table's object opened from a link: read-only, with Back](images/dbmanager-pickable.png)

![An author with the group "book · via Author · 2" opened, listing two books](images/dbmanager-referenced-by.png)

### Editing an object

On an editable table the sheet is a form. Fields are checked as you type; a
problem is shown on the field when you leave it, and **Save** refuses to send
anything while a changed field is not valid or a required field is empty (the
marked fields are summarised above the form). **Esc** in a changed field puts
its stored value back; **Discard changes** puts back every field.

![Problems shown on three fields, and the bar "3 unsaved changes"](images/dbmanager-validation.png)

- A choice between objects (a reference) is picked, not typed: **Change…**
  (**Choose…** when the field has no object yet) opens a picker with a search;
  a field that can be empty can be cleared.
- **Durations** are stored as a whole number of the field's unit and typed and
  shown as `1h30m` (also `1h 30m`, or a bare number of the unit).
- **New** (for example *New book*; **Ctrl+N**) opens an empty form; **Save**
  creates the object, and **Cancel** goes back.

![The Author picker open on a book, searching for "as": Castellan, Mira and Okafor, Tomas](images/dbmanager-picker.png)

![A new book: defaults filled in, required fields tagged, and Create](images/dbmanager-create.png)

**Save** (**Ctrl+S**) writes everything in one transaction: it all happens or
none of it does. The bar at the bottom says how many changes are unsaved and in
which parts of the sheet; click a part to go to it.

### Links

Many-to-many relations (a book's genres, its contributors) appear under
**Linked objects** as a group, for example *Genres · 1 linked*; open it to see
and follow the links. An opened group shows each linked object's link values
under its name, for example *role: Translator · position: 1* (lower case: the
example config gives the link fields no display names, so the app shows their
column names). **Edit links** opens the group's checklist in place. A
relation with no links yet is not shown; choose it from **Add link to…**. In
the checklist, tick a row to add a link,
untick it to remove one, and **Undo** takes a staged change back. Some links
carry fields of their own (a role, a position); those are edited in the row and
shown as *"Link edited"* with the old value.

![The Genres checklist with "2 to add · 1 to remove": History and Poetry will be added, Fiction will be removed](images/dbmanager-m2m.png)

![A contributor being added, with its role and position](images/dbmanager-link-fields.png)

Nothing is written until **Save**. Staged links show as *"Will be added"* and
*"Will be removed"*; removing a link that has fields shows what goes with it
before you save (*"Will be removed with its fields: …"*). **Done** closes the
checklist once its changes are saved or undone. If another program changed or
removed a link while you were editing it, the save reports it, writes nothing,
and sets your change aside; **Re-apply my change** stages it again on the link
as it is now, **Discard it** drops it.

![A contributor unticked: removed with its fields, with Undo](images/dbmanager-link-remove.png)

### Saving, conflicts and the backup

Before the **first** write after you open a database (a save, link changes
included, or a delete), the app writes a backup beside the database file, named
`<file>.<UTC timestamp>.bak` (for example `library.db.20261204T093015Z.bak`),
and a notice under the header names it, and the header's **Backup:** line shows its
name for the rest of the session. It is never replaced and the app never deletes
it. If the backup cannot be written, nothing is written. Later writes in the
same session take no new backup; opening the database again starts a new
session.

![The header's Backup line and the notice naming the backup, its path on a line of its own, after the first save](images/dbmanager-backup.png)

**To restore:** close the database (or quit FileManager), replace the database
file with the backup (copy the `.bak` over it), and open the database again.

If another program changed the object after you opened it, **Save** writes
nothing and shows the conflict: your value and the current one for each field
that differs. **Re-apply my changes** lays your edits over the object as it is
now (then save again); **Discard my changes** takes the current object. Other
changes from other programs appear the next time the app reads them; if the
database's structure changed it asks for a **Reload**; a database that another
program has locked reports *"in use by another program"* and offers **Try
again**.

![The conflict panel after a save: Yours and Now](images/dbmanager-conflict.png)

### Deleting an object

**Delete** (the button on the sheet, or **Delete** on a focused object in the
list) is offered only for tables the config allows deleting from. Before
anything is deleted a confirmation shows its **impact**: the objects deleted
with it, the references that will be cleared, the links and their data that go
with it; rows in tables the config hides are counted, not named. If your
unsaved changes to the object exist, the dialog says they are discarded.

![The delete confirmation for an author, with its impact](images/dbmanager-delete.png)

If other data depends on the object, the dialog says the object **cannot be
deleted**, lists what blocks it under *Blocking the delete*, and has no
**Delete** button. If what the delete affects changes before you confirm,
nothing is deleted and the new impact is shown. A delete is one
transaction, and the first write of a session takes the backup first.

![The delete confirmation when the delete is blocked](images/dbmanager-delete-blocked.png)

### Unsaved changes

Leaving an object with unsaved changes (choosing another object or table,
**Back**, **Forward**, **Close database**, opening another database, **Reload**) asks
*"Discard unsaved changes?"*: **Keep editing** or **Discard changes**.

![The "Discard unsaved changes?" dialog](images/dbmanager-leave.png)

Closing the FileManager window with unsaved edits asks first, whichever tool
is showing, and names the object: **Keep editing** or **Close without saving**.

![The "Close FileManager with unsaved changes?" dialog](images/dbmanager-close-prompt.png)

### Keyboard shortcuts

**Ctrl+O** open; **F5** or **Ctrl+R** reload; **F8** config problems; **Ctrl+S**
save; **Ctrl+N** new; **Ctrl+F** search; **Alt+Left** and **Alt+Right** back and
forward; **F6** and **Shift+F6** between panes; **Up**, **Down**, **Home** and
**End** in the lists; **Page Up** and **Page Down** between pages; **Enter**
opens the focused item; **Delete** deletes the focused object; **Esc** undoes
the edit in the focused field or closes a picker or menu; **Ctrl+E** Edit
config (developer mode). The tool's own shortcuts list shows the same rows,
from its header.

![The Database Manager's keyboard shortcuts list](images/dbmanager-shortcuts.png)

---

## Entering paths

The Schedule Creator and the Pipeline have path fields. In every path field:

- The path is used when you press **Enter** or leave the field.
- Paste freely: the quotes that File Explorer's **Copy as path** adds are
  removed.
- **Esc** puts back the path that was there before you started typing.
- Clearing the field and pressing **Enter** removes the file or folder.
- Paths must be **full paths**, starting with a drive letter (`C:\…`) or a
  network share (`\\server\share\…`). A relative path like
  `schedules\week.txt` is rejected, because it is not clear which folder it is
  relative to.

---

## Accessibility

- Every control can be reached and used with the keyboard. **Tab** moves
  between controls; in the Tar Packager's file table, **Up** and **Down** move
  between rows.
- Every control has a name for screen readers.
- The Tar Packager's table scrolls sideways in narrow windows.
- Animations are reduced when **Show animations in Windows** is turned off.

---

## Troubleshooting

| Problem | Solution |
| --- | --- |
| A drop does nothing. | Open a manifest first (Tar Packager), and wait for any build or confirmation to finish. The overlay that appears while dragging says why a drop is not accepted. |
| A dropped file was not assigned: *already assigned*. | Drops never replace a file you chose. **Clear** the row, then drop again, or use **Browse…**. |
| A file I expected is not in the list. | It has an error in the manifest. See the red box, fix the manifest, then **Reload**. |
| **Create archive** stays grey. | Read the text next to it; see [Creating the archive](#creating-the-archive). |
| The files I chose last time are gone. | The manifest was moved or renamed. The app remembers choices per manifest location. |
| On Linux, the files were extracted into the current folder. | `-P` was missing from the `tar` command. See [Extracting the archive](#extracting-the-archive-on-the-linux-target). |
| `tar: unrecognized option '--zstd'` on the target. | The target's tar is older than 1.31 or `zstd` is not installed. Build a `.tar.gz` instead, or run `zstd -d archive.tar.zst` first, then extract the `.tar`. |
| A path with unusual characters cannot be dropped. | Rename the file or folder, or use **Browse…**. |

---

*Screenshots are generated from the real interface; see
[screenshots/README.md](screenshots/README.md) to regenerate them.*
