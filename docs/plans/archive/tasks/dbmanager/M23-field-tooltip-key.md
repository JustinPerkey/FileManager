# M23 — Database Manager config: the field `tooltip` key and the table `description` rule

Status: done (archived). Previous status: approved (2026-12-04, the human, by direct answer "Approve (Recommended)" to the explanatory-tooltips plan, with Q1–Q3 answered). Written 2026-12-04 by the planner.
Project: dbmanager (field help)   Depends on: none (the config parser and
model it builds on have landed). Blocks: dbmanager U18 (field help),
dbmanager U19 (the table description tooltip), dbmanager M24 (its
by-hand check quotes the example's tooltip). May run at the same time as
gpui-migration M14 and pipeline-dbcheck M6 (no shared file).

## Goal

Let a field entry of `dbmanager.toml` carry a `tooltip` (longer help shown
on demand), give the table `description` the same text rule, carry both
to the views through `FieldView::tooltip` and `TableView::description`,
and document and exemplify them.

## Context

### The request and the human's answers (2026-12-04, approved)

"I want the ability to add tooltips to fields in the toml." Answered by
the human, by direct answer: a field entry can set, for example,
`tooltip = "Pages in the print edition"`; hovering the field's label, or
focusing its editor, shows it (the UI, dbmanager U18). The human chose to
**keep both `help` and `tooltip`**: `help` stays the short line always
shown under the field (unchanged); `tooltip` is the longer explanation on
demand. The human also chose that each table's **existing `description`**
becomes the tooltip of the table's item in the Tables list (no new key;
the UI is dbmanager U19).

### The rules for the text (binding; the same for `tooltip` and `description`)

1. A string. Wrong type: the existing "must be a string" error.
2. Blank (empty or all whitespace): an **error** that rejects the entry,
   exactly as `help` and `description` are today (`expect_text` in
   `config/validate.rs`: "{scope}: `{key}` must not be empty").
3. Otherwise **trimmed** at both ends (`str::trim`); internal line breaks
   (a TOML multi-line string) are kept as `\n`.
4. More than **400 characters** (`chars().count()` after trimming): a
   **warning** (it does not reject the entry), and the text is cut to its
   first 400 characters, trailing whitespace of the cut removed, plus "…"
   (U+2026). Warning text, at the value's position:
   "{scope}: `{key}` is longer than 400 characters; only the first 400
   are shown" (`{key}` is `tooltip` or `description`).
5. Only field entries (`[tables.<t>.fields.<c>]`, which also configure a
   junction's link fields) accept `tooltip`. A `tooltip` key in a table
   entry, a `[many_to_many.<j>]` entry or `[defaults]` stays an unknown-key
   error, as today (no code change for that; a test proves it).

Implement 2–4 once, as a `pub(super) fn expect_help_text(ctx, scope, key,
v) -> Option<String>` (name yours) in `config/validate.rs` next to
`expect_text`, with `const HELP_TEXT_MAX_CHARS: usize = 400`, and use it
for the field `tooltip` and the table `description`. Do **not** change
`help`, `display_name` or `object_name` (they keep `expect_text`,
untrimmed, as today).

### The code you build on (`crates/fm-dbmanager/src/`)

- `config/raw.rs`: `read_field` builds a `FieldConfig { name, at, mode,
  display_name, help, field_type, .. }` literal (~364) and
  `read_field_key` matches each key (`"help" => f.help = expect_text(..)`
  ~429); an unknown key falls to the error arm. The table entry literal
  `TableConfig { .., description: None, .. }` (~173) and its key match
  (`"description" => t.description = expect_text(..)` ~199).
- `config/validate.rs`: `Ctx { diags, errors }` with `error(offset, msg)`
  and `warning(offset, msg)` (a warning does not count in `ctx.errors`, so
  it does not reject the entry), `expect_str`, `expect_text`.
- `config/model.rs` (~266): `FieldConfig::help: Option<String>`.
- `model/mod.rs` (~156): `ResolvedField { .., help: Option<String>, .. }`;
  `model/fields.rs` (~461) fills `help: cfg.and_then(|c| c.help.clone())`.
- `model/views.rs`: `FieldView { .., help, .. }` filled by `field_view`
  (~88), used for object fields and for `M2mView::link_fields` (through
  `m2m_view`); `TableView::description` (~16) filled from
  `ResolvedTable::description` (`model/resolve.rs` ~528, from the table
  config).
- The app already exposes the views: `DbmanagerModel::listed_tables() ->
  Vec<&TableView>` and `table_view(name)` (`crates/filemanager/src/tools/
  dbmanager/model.rs` ~733), so **no app model change** is needed for
  either.

### What to add

- `FieldConfig::tooltip: Option<String>` (after `help`), parsed with the
  rule above under the key `"tooltip"`.
- `ResolvedField::tooltip: Option<String>` and `FieldView::tooltip:
  Option<String>` (after `help`, documented "Longer help, shown on demand
  (hover on the label, or while the field has focus); trimmed, at most 400
  characters plus '…'"), filled like `help`. Link fields get it through
  the same `field_view`.
- The table `description` read through the new helper (so it is trimmed,
  and cut with the warning). `TableView::description`'s doc: "The
  config's `description`, trimmed, at most 400 characters plus '…': the
  tooltip of the table's item in the Tables list".

### Struct literals that must gain `tooltip: None`

`FieldConfig`: `config/raw.rs` (~364), `model/tests.rs` (~907).
`FieldView`: `crates/filemanager/src/tools/dbmanager/draft.rs` (~1491, a
test helper) and
`crates/filemanager/src/tools/dbmanager/view/tests/link_fields.rs`
(~440, `let view = |kind, rule| FieldView { .. }`). The last is a
ui-implementer file: you may add **only** the one line `tooltip: None,`
there, because the workspace does not compile without it; change nothing
else under `view/`, and say so in your report. Find any other literal
with `cargo build --workspace --all-targets` and
`cargo clippy -p fm-shoot --all-targets`.

### Examples and docs

- `examples/dbmanager/example.toml` (LF endings, `.gitattributes`):
  - `[tables.book]`: add `description = "Every title the press publishes, in print or not"`.
  - `[tables.book.fields.pages]`: add `tooltip = "Pages in the print edition"`.
  - `[tables.contribution.fields.role]`: add `tooltip = "What this person did for the book"`.
  The doc's "Complete example" must stay a verbatim copy
  (`config::tests::doc_contains_example`): paste the same lines into
  `docs/dbmanager-config.md`.
- `examples/dbmanager/starter.toml`: in the field example block
  (`# [tables.author.fields.born]`), one commented line
  `# tooltip = "The year the author was born"   # shown on hover or focus`.
  It must stay inert (`config::tests::starter_is_inert`).
- `docs/dbmanager-config.md`:
  - Tables table, `description` row: Meaning becomes "shown as the tooltip
    of the table in the Tables list; up to 400 characters".
  - Fields table: split the `display_name`, `help` row into
    `display_name` ("the field's label"), `help` ("a short line always
    shown under the field") and a new `tooltip` row (all kinds): "longer
    help shown when the label is hovered or the field has focus; up to
    400 characters; line breaks are kept". Add one sentence after the
    table: "`help` is always visible; `tooltip` is shown on demand. Use
    `help` for a few words the user needs every time, `tooltip` for the
    explanation."
  - Errors list: "an empty (all-whitespace) `display_name`, `help`,
    `description`, `tooltip` or `object_name`".
  - Diagnostics table: a row "`tooltip` or table `description` longer than
    400 characters | warning | cut to the first 400 characters, followed
    by …".
- `docs/dbmanager.md`, `docs/dbmanager-e2e.md`, the manual: **not** in
  this task (dbmanager M24 owns them, to avoid two tasks editing one
  file).

### Rules from `CLAUDE.md` that bind this task

- `fm-dbmanager` depends on `fm-core` only and never on the GPUI stack,
  not even in tests.
- Tests that touch the filesystem run in a temporary directory; the config
  tests here are pure (`parse` over strings), keep them so.
- Config that cannot be used fails closed: nothing here makes anything
  more editable; a blank `tooltip` rejects its field entry, which leaves
  the field read-only (existing behaviour of a rejected entry).
- `cargo fmt` clean; clippy `pedantic`, `-D warnings`.

## Files

Edit: `crates/fm-dbmanager/src/config/{raw.rs, validate.rs, model.rs,
tests.rs}`, `crates/fm-dbmanager/src/model/{mod.rs, fields.rs, views.rs,
tests.rs}`; `crates/filemanager/src/tools/dbmanager/draft.rs` (test
literal); the one line in `crates/filemanager/src/tools/dbmanager/view/tests/link_fields.rs`;
`crates/filemanager/src/tools/dbmanager/tests.rs` (one model test, below);
`examples/dbmanager/{example.toml, starter.toml}`;
`docs/dbmanager-config.md`.

Do not touch: `crates/filemanager/src/tools/dbmanager/{model.rs, text.rs}`
(no change needed), any other `view/` file, fm-ui, `docs/dbmanager.md`,
`docs/dbmanager-e2e.md`, the manual.

## Acceptance criteria

- `tooltip = "Pages in the print edition"` on a field: `FieldConfig::tooltip`
  and the resolved `FieldView::tooltip` are `Some("Pages in the print
  edition")`; no diagnostic.
- `tooltip = "  two\nlines  "` (TOML basic string with `\n`) gives
  "two\nlines".
- `tooltip = "   "` is one error at the value's position and rejects the
  field entry (the field resolves read-only).
- A 401-character `tooltip` gives one warning with the wording above, the
  entry stays valid, and the value is the first 400 characters plus "…"
  (401 characters); exactly 400 characters: no warning, unchanged. Count
  characters, not bytes (test with a non-ASCII text).
- `tooltip` on `[tables.x]`, on `[many_to_many.x]` and in `[defaults]` is
  the existing unknown-key error.
- A link field's `tooltip` (`[tables.contribution.fields.role]` in the
  example) reaches `M2mView::link_fields[..].tooltip` on both sides
  (book's Contributors, author's Contributions).
- `description = "  Books  "` gives `TableView::description ==
  Some("Books")`; a 500-character description gives the warning (naming
  `description`) and the cut text; blank stays the existing error.
- With the example config, `DbmanagerModel::listed_tables()` returns Books
  with `description == Some("Every title the press publishes, in print or
  not")` and Authors with `None` (a test in the app's `tools/dbmanager/tests.rs`,
  through the existing `FixtureEnv`).
- `doc_contains_example` and `starter_is_inert` pass.

## Tests proving completion

`fm-dbmanager` `config/tests.rs`: `tooltip_parsed_and_trimmed`,
`tooltip_keeps_line_breaks`, `tooltip_blank_rejects_field`,
`tooltip_over_400_warns_and_cuts` (ASCII and non-ASCII, the 400 boundary),
`tooltip_not_a_table_or_relation_key`, `description_trimmed_and_cut`.
`model/tests.rs`: `field_tooltip_reaches_view`,
`link_field_tooltip_reaches_both_sides`, `example_book_description`.
App `tools/dbmanager/tests.rs`: `listed_tables_carry_description`.

```sh
cargo test -p fm-dbmanager
cargo test -p filemanager tools::dbmanager
cargo test --workspace
cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings
cargo clippy -p fm-shoot --all-targets -- -D warnings
cargo fmt --all --check
```

## Out of scope

- Drawing anything: the dashed label underline, hover help and focus tip
  (dbmanager U18); the Tables list tooltip (dbmanager U19).
- Tooltips on many-to-many headings or relations (not requested).
- Changing `help` (kept as is, by the human's answer).
- The Database Manager's button copy and the by-hand hover check
  (dbmanager M24).

## Risks

- The example config feeds many tests (fm-dbmanager model, session and
  tool tests; the app's `FixtureEnv` and its derived configs such as
  `DELETE_BLOCKED_CONFIG`; the Pipeline's check). New keys change no
  mode, rule or label, so no assertion should move; any test that
  compares a whole `TableView`/`FieldView` or the config's text or hash
  against a literal must be updated to include the new values, and only
  that.
- `description` was untrimmed and never drawn; trimming and cutting it
  changes no visible behaviour today.
- Screenshots: once U18 lands, the Books sheet shows a dashed underline
  under "Pages"; images are regenerated by layout L6, not here.
