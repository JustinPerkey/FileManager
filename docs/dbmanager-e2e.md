# Database Manager end-to-end check

Manual checklist for the portable Windows exe. Run it on Windows 11 with the
release exe from CI, copied alone into an empty folder. Use throwaway files in
a scratch folder, never a real database or the real config of a machine in use.
It is run later, with the exe of the CI run that turns `windows-build` back on;
it was not run when it was written.

The check deploys a config under `%ProgramData%\FileManager\`. On a machine
that already has `dbmanager.toml` there, move it aside first and put it back
afterwards.

- Commit SHA tested: _(fill in)_
- Build number / CI artifact (`FileManager-<version>-x64.exe`): _(fill in)_
- Tester / date: _(fill in)_
- Windows version: _(fill in)_
- Result of the whole check: _(pass / fail, fill in)_

## Setup

1. Copy the exe alone into a new empty folder, `C:\scratch\fm\`.
2. Create `C:\scratch\data\` and, from `examples/dbmanager/schema.sql`, a
   database `library.db` in it (for example `sqlite3 library.db < schema.sql`).
   Keep an untouched copy, `library-original.db`, elsewhere.
3. Copy `examples/dbmanager/example.toml` to
   `%ProgramData%\FileManager\dbmanager.toml` (create the folder if needed; an
   administrator prompt is expected).

## Steps

Record the result of each step (pass / fail and a note).

1. Start the exe and choose **Database Manager**. It shows the empty state
   with no recent databases and no config notice. Result: _(fill in)_
2. **Open database…** (Ctrl+O). The dialog lists SQLite databases first, with
   **All files** as the other choice. Open `library.db`. The tables the config
   lists are shown (not `publisher`, which is pickable, or `audit_log`, which the config hides).
   Result: _(fill in)_
3. Open a book. Change its title and the audio length typed as `1h30m`. Both
   show as edited and the save bar counts them. Result: _(fill in)_
4. Type a value above a limit (the price). The field shows its problem when you
   leave it, and **Save** is refused with the marked fields. Fix it. Result:
   _(fill in)_
5. **Save** (Ctrl+S). It saves, and a notice names a backup,
   `library.db.<UTC timestamp>.bak`, which now exists beside the database.
   Save again: no second backup. Result: _(fill in)_
6. In **Linked objects**, **Edit links** on genres: tick one genre and untick
   another, and see them as *Will be added* and *Will be removed*. **Save**.
   Reopen the book: the links are as saved. Result: _(fill in)_
7. For the relation with link fields (a book's authors with a role): add an
   author, edit the role, save. Then untick an author that has a role: the
   sheet says what goes with it (*Will be removed with its fields*). Save.
   Result: _(fill in)_
8. Open a genre: it has no **Delete** (`genre` does not set `allow_delete`).
   Open author *Lindqvist, Ada* and press **Delete**: the dialog lists what is
   deleted with her (Books: *The Quiet Harbour*, *A Short Winter*;
   Contributions: *Maps of Nowhere*; and those books' genre links, loans and
   contributors) and has a **Delete** button. Cancel. Open member *Priya
   Raman*, **Delete**: the dialog says 1 loan will have Member cleared. Cancel.
   Then, in the deployed config, change publisher's `mode = "pickable"` to
   `mode = "editable"` and add `allow_delete = true`; after the reload, open
   publisher *Northwind Press*, **Delete**: the dialog says it cannot be
   deleted, lists the 2 books that block it, and has no **Delete** button.
   Close it and put the example config back. Result: _(fill in)_
9. Create a new author (**New author**, Ctrl+N; save with Create), then delete
   it: the dialog says nothing else is affected, confirm, and the notice says
   *Deleted ...*. Delete *Salt and Iron*: the dialog counts its 2 genre
   links, its contributor with role translator and its loan; confirm. Result: _(fill in)_
10. With the app running and the database open, edit
    `%ProgramData%\FileManager\dbmanager.toml` in Notepad (make a table
    read-only) and save it. Within a moment the app shows *The config was
    reloaded*, with no restart, and the table is read-only. Make an edit in
    another editable field first and repeat: your unsaved edit is kept. Result:
    _(fill in)_
11. Break the config (a syntax error) and save it. Everything becomes read-only
    with the reason shown. Fix it again: editing returns. Result: _(fill in)_
12. Press Ctrl+Alt+Shift+D, then **Edit config**. The file opens in the default
    editor. Delete the config, press **Edit config** again: a commented starter
    file is created and opened, and the notice says so. Put the example config
    back. Result: _(fill in)_
13. Concurrency: change the object you have open from another program (SQLite's
    shell), then **Save** an edit of it. The conflict panel shows your value
    and the current one; **Re-apply my changes** and save again works. Result:
    _(fill in)_
14. Restore: close the database, replace `library.db` with the backup from step
    5, open it again. The data is as before the first save. Result: _(fill in)_
15. Make an edit and do not save it. Close the window: it asks *Close
    FileManager with unsaved changes?* and names the object. **Keep editing**
    keeps the window; close again and choose **Close without saving**: the
    app closes and the database is unchanged. Result: _(fill in)_
16. Start the exe again. The most recent database opens on start. Move
    `library.db` away and start again: the app starts empty and says which
    database could not be opened. Drop `library.db` back on the window: it opens.
    Drop two files at once: it is refused, nothing changes. Result: _(fill in)_

## Cleanup

Delete `C:\scratch\` and restore any `dbmanager.toml` you moved aside.
