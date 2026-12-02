# M5 — The model: overlay the config on the schema

Status: done (archived). Previous status: done (2026-11-18). Review rounds 1 and 2 applied; the reviewer
approved. Open P3 for the planner: a single *valid* many-to-many entry whose
declaration fails against the schema (non-FK `columns`, or a pair that is not
a key) still leaves the table an ordinary editable table with only a warning;
for consistency it could get the forced read-only listed-table rule used for a
rejected declaration. (Approved 2026-11-18; revised 2026-11-16: editable defaults, durations,
link fields; then the `pickable` table mode)
Project: dbmanager   Depends on: M2 (landed), M3 (landed), M4 (landed)

## Goal

Combine the introspected schema and the parsed config into a resolved
`Model`. The model holds every table's mode, every field's kind, mode and
rule, labels, ordering, search columns, FK links, reverse relations, and
many-to-many relations with their link fields. It carries a diagnostic for
every mismatch and exposes the per-table view types the UI will render.

## Context

The Database Manager (`dbmanager`) shows a SQLite database as tables of
objects. The structure comes from the database, and the TOML config
overlays modes, bounds, durations, labels and many-to-many relations.
**Anything the config does not mention is editable**: the built-in defaults
are `editable` for tables, fields and relations, `allow_create = true` and
`allow_delete = false`. The forced read-only rules still apply.

**The rules to implement are in `docs/dbmanager-config.md`** (written by
M3). Implement these sections, plus every row of "Diagnostics" that needs
the schema:

- "Defaults", "Tables", "Fields";
- "Kinds", "Durations", "Forced read-only";
- "Labels", "Foreign keys and reverse relations", "Many-to-many".

Where this task plan adds detail, it agrees with the doc. If you find a
conflict, stop and report it rather than choosing.

Builds on:

- M2, `crates/fm-dbmanager/src/schema/`:
  - `introspect`, `Schema`, `Table`;
  - `Column`, with `affinity`, `declared_type`, `not_null`, `default_sql`,
    `generated`, `pk_position` and `is_rowid_alias`;
  - `Identity`, `ForeignKey` (`from`, `to_table`, `to_columns`, `on_delete`,
    `target`), `unique_keys`, `has_triggers`, `skipped`;
  - `Schema::table`, `Table::column`, `Schema::referencing`;
  - `Ident`, the only way a name reaches SQL.
- M3, `src/config/`:
  - `parse`, `ConfigReport`, `Config`;
  - `Defaults { table_mode, field_mode, relation_mode }`;
  - `TableEntry`/`FieldEntry`/`M2mEntry` (`Valid` | `Rejected { hidden }`; a
    rejected table also carries `fields: Vec<FieldEntry>`),
    with explicit-vs-inherited flags on `mode`, `allow_create` and
    `allow_delete`;
  - `Config::fail_closed()` (all defaults read-only, used after a syntax
    error or an unsupported `version`);
  - `LabelTemplate`, `Bound` (`Int` | `Float` | `Duration(text)`),
    `AllowedValues`;
  - `TableMode`, `FieldMode`, `RelationMode`, `DurationUnit`;
  - `ConfigDiagnostic`, and entry positions.
- M4: `src/value.rs` `DbValue`, plus `src/rules/`, which provides:
  - `FieldKind` (incl. `Duration`), `FieldRule` (incl. `unit`) and
    `AllowedValue`;
  - `duration::{parse, format}`.

Rules that bind this task:

- No tauri. fmt and clippy pedantic clean, with only a scoped `#[expect]`.
  Tests run in temp dirs, on databases built from SQL text or from
  `examples/dbmanager/schema.sql`.
- **Fail closed.** An error never leaves anything more editable than its
  entry would have.
  - A rejected or erroneous field is read-only, even though the default is
    editable. It is hidden only if its own valid entry asked for hidden.
  - A rejected table entry makes the table read-only (or hidden, if it
    validly asked for hidden). **Its field entries, kept in
    `TableEntry::Rejected.fields`, still hide their fields:** a field whose
    entry (valid or rejected) asks for `hidden` stays hidden, and every other
    field of the table is read-only. A table-level typo must never reveal a
    hidden column.
  - Diagnostics that narrow the defaults (an unknown top-level key, a
    wrong-typed `defaults`/`tables`/`many_to_many`) arrive as read-only
    `Defaults`. Apply them like any defaults.
  - A rejected relation entry makes the relation read-only.
- **Hidden never leaks.**
  - Hidden fields are absent from every view.
  - Hidden tables are absent from the table list and are never link targets
    (`navigable: false`).
  - Hidden tables never contribute reverse relations or checklist sides.
- Boundary types:
  - derive `Clone, Debug, PartialEq, Serialize, ts_rs::TS`, with camelCase;
  - no `bigint`;
  - no name already used in `apps/desktop/src/lib/generated/`;
  - exported through `EXPORTERS` in
    `apps/desktop/src-tauri/src/generated_types.rs`, then regenerated.

### Resolution details

- **Kind inference** (`rules::infer_kind(&Column, strict: bool) ->
  FieldKind`) applies the doc's seven ordered rules. There is no date rule:
  NUMERIC affinity is `real`. `type` then overrides the kind according to
  the doc's compatibility table, STRICT tables included. `duration` comes
  only from `type`.
- **Field rule:**
  - `nullable = config.nullable.unwrap_or(!column.not_null)`.
  - Bounds are applied when they are valid for the kind:
    - integer bounds must be TOML integers;
    - real bounds accept both forms and are stored as canonical decimal
      text;
    - duration bounds accept a duration string or an integer count, and are
      parsed with the field's unit (default `seconds`). Not a whole number of
      units is an error. They are stored as canonical duration text;
    - lengths and pattern apply only to text;
    - `allowed` applies only to integer and text, with matching value types,
      and labels default to the value text.
  - `empty_is_null` defaults to `nullable && kind == Text`. Setting it on a
    non-nullable or non-text field is an error.
  - `unit` is `Some` iff the kind is duration.
  - Read-only fields still get a rule (kind, unit, nullable, any valid
    bounds), which the read layer later uses to flag legacy values.
- **Table modes:** the valid entry's `mode`. Otherwise not listed, for a
  junction used as many-to-many. Otherwise `defaults.table_mode`. A
  rejected entry makes the table read-only (or hidden).
- **Pickable tables** (`mode = "pickable"`, a lookup table the human asked
  for): not in the table list, but otherwise visible. In detail:
  - every field is read-only (an explicit `editable`/`create-only` field entry
    is a warning, as in a read-only table); `can_create` and `can_delete` are
    false (an explicit `allow_create`/`allow_delete` is a warning);
  - it **is** a valid FK target: FK fields into it are editable (picking from
    it) and **navigable**; following such a link opens the object
    **read-only**. Reason: the user must be able to see what they picked, and
    a lookup table hidden from the list must not become editable by the back
    door of a link;
  - it is a valid other side of a many-to-many checklist (the checklist shows
    on the other table's objects); on a pickable object's own (read-only) view,
    its checklists and reverse relations show read-only;
  - it is **not** hidden: its rows are labelled in delete impact like any
    visible table;
  - `mode = "pickable"` on a junction used as many-to-many is a warning and
    means "not listed".
  - `TableView` is produced for it (the UI needs its fields to show an object
    opened through a link) with `mode: "pickable"`; the UI leaves it out of
    the table list by that mode. `Model::table(name)` returns it.
- **Field modes:**
  - The entry's `mode`, otherwise `defaults.field_mode`.
  - A read-only table makes every field read-only. An explicit
    `editable`/`create-only` there is a warning.
  - Forced read-only follows the doc: an explicit request is an error, an
    inherited one is silently narrowed.
  - "Rowid alias" always means `Column::is_rowid_alias` from M2. That
    excludes `INTEGER PRIMARY KEY DESC`, which SQLite does not treat as an
    alias.
    - Such a column is an ordinary primary-key column: nullable unless
      declared `NOT NULL`, and create-only by inheritance.
    - Its table's identity is the rowid.
    - Its `is_key` is true, because it is part of the primary key, but it is
      not the identity.
  - **A primary-key column that is not a rowid alias:** an inherited
    `editable` becomes `create-only`; an explicit `editable` is an error
    (suggest `create-only`); an explicit `create-only` is kept.
  - The effective mode is `editable`, `read-only`, `create-only` or
    `hidden`.
- **Create/delete:**
  - `can_create = table editable && allow_create && no blocking column`,
    where `allow_create` defaults to `true`. A blocking column is a `NOT
    NULL` column that is neither editable nor create-only, has no default,
    and is not a rowid alias.
  - If a column blocks, the diagnostic names it: an error when
    `allow_create` was explicit, a warning when it was inherited.
  - `can_delete = table editable && allow_delete`, where `allow_delete`
    defaults to `false`.
  - An explicit `allow_create`/`allow_delete` on a non-editable table is a
    warning.
- **Column defaults:** `default_sql` is parsed as a literal when it is a
  signed integer, a real, a single-quoted string (`''` escapes), `NULL`,
  `TRUE` or `FALSE` (→ `1`/`0`). For a duration field, an integer literal
  becomes `DbValue::Duration(format(n, unit))`. Anything else
  (`CURRENT_TIMESTAMP`, `(expr)`) means "has a default, value unknown".
- **Labels:**
  - Resolve template placeholders to column indexes. An unknown or hidden
    column is an error, and the default label is used.
  - The default label follows the doc.
  - Search columns are the label's columns **minus durations**.
  - `order_by` is resolved. An unknown or hidden column is an error, and the
    default order is used.
  - The default order is the label columns ascending, then the identity.
- **Foreign keys:**
  - A single-column FK whose `target` exists becomes a link field
    (`ForeignKeyView`) **only if the target table has a `TableView`**, that
    is, it is listed or pickable. Such a link is navigable.
  - A FK into a hidden table, or into a junction that is not listed, gets
    **no `ForeignKeyView`**. The column is a plain read-only field, so its
    raw value shows and nothing names the target. This follows "hidden never
    leaks".
  - For a multi-column FK, each column is read-only, and only the first
    column carries the link.
  - A FK with a missing target is a warning, and the column is a plain
    field.
  - A FK whose target is not the parent's primary key or a unique key
    (`FkTarget.is_key == false`, compared as sets) is a **warning**, and the
    column is a plain read-only field.
    - The warning says: "the foreign key from `t.c` to `p(x)` does not
      reference a primary or unique key; SQLite will refuse changes that
      touch it".
    - The table's `can_create` and `can_delete` are unaffected. SQLite
      reports such writes itself as `ConstraintFailed`.
- **Reverse relations** of table T: every FK from a non-hidden table (T
  itself included, for self-references) to T, except FKs of junctions used
  as many-to-many.
- **Many-to-many:** detection and declaration work exactly as the doc says.
  Only declared junctions may have extra columns. Self-referential
  junctions are not many-to-many, and declaring one is a warning.
  - **Relation mode:** the entry's `mode`, otherwise
    `defaults.relation_mode`. A rejected entry makes the relation read-only.
  - **Link fields:** every junction column other than the two relation
    columns. Each is resolved exactly like an ordinary field of the junction
    table, from `[tables.<junction>.fields.*]` and `defaults.field_mode`,
    with the forced read-only rules. Extra FK columns are link fields with a
    `ForeignKeyView`.

    A junction table entry that was rejected makes every link field
    read-only. A junction listed as `read-only` makes them read-only too.
    The default (not listed) does not.
  - **Adding links:** possible iff every `NOT NULL` junction column without a
    default is a relation column, or an editable/create-only link field.
    Otherwise the relation is read-only, with an error if its `mode` was
    explicit and a warning if it was inherited.
  - **Per side:** take side S of relation R, with other side O.
    - The checklist exists iff O is not hidden and R's mode is not hidden.
    - It is editable iff R is effectively `editable`, S's table is editable,
      and links can be added.
    - Link fields are shown on both sides. Their modes are as resolved, but
      they are read-only on a side whose checklist is read-only.
- **Diagnostics** combine the config diagnostics (from `ConfigReport`) with
  the schema-dependent ones.
  - Each has `table`/`column` set, plus the line/col of its config entry
    when it comes from one.
  - These are warnings: unknown tables, fields and junctions, and names of
    skipped tables (views, virtual, shadow, internal, no identity).
  - Sort by line (config first), then table, then column.
- **Relation ids** are strings, opaque to the UI and stable for a given
  schema: `fk:<table>:<fk id>` and `m2m:<junction>`.

### Types

The internal shapes are up to you, but M6–M9 need all of this per table:

- the schema index and `Identity`;
- the visible fields, with effective modes and rules;
- the label template as column indexes, plus the search and order columns;
- FK fields with their target table and target columns;
- the reverse relations;
- the many-to-many relations per side: junction table, this side's column,
  the other side's column, the other table, the mode on this side, whether
  links can be added, the resolved link fields (hidden ones included,
  flagged), and the junction's identity.

```rust
pub fn resolve(schema: &Schema, config: &ConfigReport) -> Model;
impl Model {
    pub fn diagnostics(&self) -> &[ConfigDiagnostic];
    pub fn table_views(&self) -> Vec<TableView>;   // listed and pickable tables, schema order
    pub fn table(&self, name: &str) -> Option<&ResolvedTable>;  // exact SQL name; hidden/unlisted junction → None
}
```

The boundary views are exported:

```rust
pub struct TableView {
    pub name: String, pub display_name: String, pub description: Option<String>,
    pub object_name: Option<String>,     // config `object_name`; None when not configured (no guessing)
    pub mode: TableMode,                 // editable | read-only | pickable (never hidden here);
                                         // pickable tables are not shown in the table list
    pub can_create: bool, pub can_delete: bool, pub searchable: bool,
    pub has_triggers: bool,
    pub fields: Vec<FieldView>,          // display order (field_order, then column order)
    pub referenced_by: Vec<ReverseRelationView>,
    pub many_to_many: Vec<M2mView>,
}
pub struct FieldView {
    pub column: String, pub display_name: String, pub help: Option<String>,
    pub mode: FieldMode,                 // editable | read-only | create-only (never hidden)
    pub kind: FieldKind, pub declared_type: String, pub rule: FieldRule,
    pub is_key: bool,                    // part of the identity / primary key
    pub required_on_create: bool,        // NOT NULL, no default, not a rowid alias
    pub has_default: bool, pub default_value: Option<DbValue>,
    pub multiline: bool,
    pub foreign_key: Option<ForeignKeyView>,
}
pub struct ForeignKeyView { pub table: String, pub table_display_name: Option<String>, pub navigable: bool }
pub struct ReverseRelationView { pub relation: String, pub table: String, pub table_display_name: String, pub via: String }
pub struct M2mView {
    pub relation: String, pub other_table: String, pub heading: String,
    pub mode: RelationMode,              // this side: editable | read-only
    pub link_fields: Vec<FieldView>,     // visible link fields, junction column order;
                                         // required_on_create means "required when adding a link"
}
```

A `ForeignKeyView` exists only for targets that have a `TableView`, so
`navigable` is always `true` and `table_display_name` always `Some` in v1.
Both stay in the type so the contract does not change if that is relaxed.
`via` is the referencing field's display name(s), joined by `, `.

Append `TableView` to `EXPORTERS` (its referenced types follow), then
regenerate.

### From the M4 review (2026-11-18)

M4 (`src/rules/`) has landed. This milestone is the **only producer of
`FieldRule`**, so `validate` relies on it in two ways.

**Canonical bounds only.**

- `validate` silently skips a `min`/`max` it cannot parse for the kind,
  which means it fails open. Every bound you emit must already be canonical:
  - integer: canonical decimal;
  - real: finite decimal text matching the real grammar;
  - duration: `duration::format` text in the field's unit.
- Test `resolved_rules_are_canonical`. For every field of
  `example.toml` + `schema.sql`, and for a config that exercises every kind
  and bound form, check that each `min`/`max`:
  - re-parses under its kind;
  - round-trips unchanged (`duration::parse` then `format`, or integer
    re-canonicalisation).

**Compile patterns at resolve time.**

- Compile each `pattern` anchored (`^(?:p)$`) with `regex`. A pattern that
  fails to compile would make every value `patternMismatch`.
- On failure: an error at the `pattern` key, the pattern is dropped, and the
  field is read-only, as for any invalid bound.

**Pattern dialect: shorthand classes are not allowed.**

- Rust `regex` is Unicode-aware by default (`\d` = `\p{Nd}`, and `\w` and
  `\s` are Unicode). JS `RegExp` with the `u` flag keeps `\d`, `\w` and
  `\b` ASCII-only, and its `\s` is a different set. The authoritative
  (Rust) check and the inline (TS) check would disagree on non-ASCII input.
- Rather than translating one dialect into the other, **reject the
  shorthand classes**:
  - a pattern containing an unescaped `\d`, `\D`, `\w`, `\W`, `\s`,
    `\S`, `\b` or `\B` (outside or inside `[...]`) is an **error** at the
    `pattern` key; the pattern is dropped and the field is read-only;
  - the message suggests explicit classes: `[0-9]`, `[A-Za-z0-9_]`,
    `[ \t\r\n]`.
- `.` also differs (JS excludes `\r`, U+2028 and U+2029). An unescaped `.`
  outside `[...]` is a **warning** suggesting `[^\n]`; the pattern still
  applies.
- Detect these with a small scanner that tracks backslash escapes and
  bracket depth. Do not add `regex-syntax` just for this.
- Tests:
  - `pattern_shorthand_rejected`;
  - `pattern_dot_warns`;
  - escaped forms (`\\d`, `\.`) are not flagged.

**This milestone edits the reference doc and the examples.**

- `docs/dbmanager-config.md`, "Fields" (the pattern dialect paragraph,
  around line 339): remove `\d \w \s` from the "common subset". Say that
  shorthand classes are rejected and `.` is warned about, and why.
- Add both rules to the diagnostics table.
- `examples/dbmanager/example.toml` and the doc's copy of it: `member.email`
  becomes `pattern = '[^@ \t\r\n]+@[^@ \t\r\n]+'`. `doc_contains_example`
  must keep passing, and the example must still resolve with zero
  diagnostics.
- `examples/dbmanager/validation-cases.json`: add at least these vectors,
  which must pass in Rust here and in the TS mirror later:
  - pattern `[0-9]+` with input `"٣"` (U+0663) → `patternMismatch`;
  - pattern `[0-9]+` with input `"3"` → ok;
  - pattern `[^ \t\r\n]+` with input containing U+00A0 (no-break space) →
    ok, because it is not in the explicit class;
  - pattern `a[ \t]b` with input `"a\u3000b"` → `patternMismatch`.

## Files

Create `crates/fm-dbmanager/src/model/{mod.rs, resolve.rs, kinds.rs (or in
rules/), labels.rs, m2m.rs, views.rs, tests.rs}`.

Edit:

- `src/lib.rs`;
- `src/rules/` (for `infer_kind`, if it lives there);
- `apps/desktop/src-tauri/src/generated_types.rs`, and the generated files;
- `CLAUDE.md` (layout: `src/model/`).

Do not touch the frontend outside `lib/generated/`, other crates, or
`docs/plans/`. If the doc needs a correction, make it in
`docs/dbmanager-config.md` and say so in the hand-off to the reviewer.

## Acceptance criteria

**`examples/dbmanager/schema.sql` + `examples/dbmanager/example.toml`
resolve with zero diagnostics, and:**

- Listing and hiding:
  - `audit_log`, `book_genre` and `contribution` are absent from
    `table_views()`;
  - `author.internal_note` is absent.
- Field modes:
  - `book.revision` is read-only;
  - `book.isbn` is create-only;
  - `book.id` is read-only with `is_key`;
  - `book.title`, `book.pages` and `member.name` are editable by default.
- Kinds:
  - `book.in_print` and `loan.returned` are bool;
  - `book.audio_length` is a duration with unit seconds and rule bounds
    `"1m"`/`"4d4h"` (canonical form of the configured `"100h"`);
  - `loan.loan_period` is a duration whose default value is `"14d"`.
- Links:
  - `book.author_id` links to `author` and is navigable;
  - `publisher` is a **pickable** table (`TableView.mode == "pickable"`,
    every field read-only), and `book.publisher_id` is still editable
    (picking from a pickable table is allowed) and navigable.
- Many-to-many:
  - `book` and `genre` each have an editable `M2mView` for `m2m:book_genre`,
    with headings "Genres" and "Books" and no link fields;
  - `book` and `author` each have an editable `M2mView` for
    `m2m:contribution`, with link fields `role` (enum) and `position`
    (integer 1–99), and `role` has a default;
  - `author` has a reverse relation from `book` and none from
    `contribution`;
  - `book` has no reverse relation from `book_genre`.
- Labels and permissions:
  - genre's label is `{name}`;
  - `author`'s `object_name` is `"author"`; a table without the key (for
    example any table with no config) has `object_name: None`;
  - `can_create` is true for author, book, genre, member and loan, and false
    for publisher;
  - `can_delete` is true for author, book, member and loan, and false for
    genre.

**With no config** (`ConfigReport` of an empty string):

- every table is editable;
- fields are editable except the forced ones, and PK columns are
  create-only;
- `can_create` is true where no column blocks it, and `can_delete` is false;
- `book_genre` is detected, unlisted, with editable checklists on both
  sides;
- `contribution` is not detected (extra columns): it is an ordinary editable
  table, with reverse relations on `book` and `author`.

**Fail closed for the whole config:**

- A `ConfigReport` from text with a TOML syntax error (which M3 turns into
  `Config::fail_closed()`) resolves with every table, field and relation
  read-only, and hidden nothing. The same holds for `version = 2`.

**Diagnostics:**

- With `[defaults] table_mode = "read-only"`, everything is read-only
  unless stated, and explicit field `editable` entries in read-only tables
  warn.
- There is one test per diagnostics-table row that needs the schema,
  asserting severity, position (or table/column) and effect. That includes
  explicit-vs-inherited create blocking and link-adding blocking.

**Kinds and forced read-only:**

- Kind inference covers all seven rules and the `type` compatibility table,
  STRICT tables and `duration` included.
- An explicit `editable` on a rowid alias, a generated column, a blob, an
  untyped column, a multi-column FK or a FK into a hidden table is an error,
  and the field is read-only. The same through the editable default is
  silent and read-only. An inherited `editable` on a text PK becomes
  `create-only`.

**Fail closed and link fields:**

- A table entry with an unknown key leaves that table read-only, although
  the default is editable. A field entry with an error leaves that field
  read-only.
- A link field that is `NOT NULL` without a default and `hidden` makes the
  relation read-only: an error if the relation `mode` was explicit, a
  warning otherwise.
- A link field with a duration `type` resolves like any duration field.
- A self-referential junction is not many-to-many.
- `enabled = false` makes a junction an ordinary visible table with reverse
  relations.
- A hidden side removes the checklist from the other side.
- A relation with `mode = "read-only"` gives read-only checklists and link
  fields on both sides.

**Build:**

- Generated types are current, with no `bigint`.
- fmt, clippy pedantic and `cargo test --workspace` pass.

## Tests proving completion

Also, from the M4 review: `resolved_rules_are_canonical`,
`pattern_shorthand_rejected`, `pattern_dot_warns`,
`pattern_compile_failure_is_read_only`, and the updated
`example_resolves_clean`, `doc_contains_example` and `shared_vectors_pass`.

`src/model/tests.rs`:

- Defaults and configs:
  - `example_resolves_clean`
  - `no_config_is_editable`
  - `pickable_table_semantics` (read-only fields, no create/delete, valid FK
    target and navigable, valid m2m other side, warnings for explicit
    editable fields and allow flags, error in `[defaults]`, warning on a
    junction)
  - `syntax_error_config_is_read_only`
  - `read_only_default_policy`
- Kinds:
  - `kind_inference_rules`
  - `type_override_compatibility`
  - `strict_table_kinds`
  - `duration_fields_resolve`
  - `duration_bound_precision`
- Modes and fail closed:
  - `forced_read_only_explicit_is_error`
  - `forced_read_only_inherited_is_silent`
  - `primary_key_inherited_becomes_create_only`
  - `fail_closed_rejected_table`
  - `rejected_table_keeps_hidden_fields`: with `[tables.author]` carrying an
    unknown key and `internal_note` set to `mode = "hidden"`, `author` is
    read-only, `internal_note` is absent from `TableView.fields`, and the
    other fields are read-only
  - `unknown_top_level_key_is_read_only_policy`: `[table.secrets]` makes
    every unconfigured table read-only
  - `fail_closed_rejected_field`
  - `field_in_read_only_table_warns`
- Rules:
  - `nullable_cannot_loosen`
  - `bounds_must_fit_kind`
  - `fk_field_bounds_rejected`
- Create and defaults:
  - `allow_create_blocked_explicit_error`
  - `allow_create_blocked_inherited_warning`
  - `delete_off_by_default`
  - `default_literals_parsed`
- Labels and ordering:
  - `labels_default_and_template`
  - `label_hidden_column_rejected`
  - `search_skips_durations`
  - `order_by_resolution`
- Names and links:
  - `unknown_table_and_field_warn`
  - `skipped_table_named_warns`
  - `fk_missing_target_warns`
  - `fk_target_not_a_key_warns`
  - `integer_primary_key_desc_is_not_an_alias` (create-only PK column;
    identity is the rowid)
  - `reverse_relations`
- Many-to-many:
  - `m2m_detected`
  - `m2m_declared_with_link_fields`
  - `m2m_link_field_blocks_adding`
  - `m2m_self_reference_not_supported`
  - `m2m_disabled`
  - `m2m_hidden_side`
  - `m2m_read_only_relation`
- `diagnostics_sorted`

Run `cargo test -p fm-dbmanager`, then regenerate, then
`cargo test --workspace`, then fmt and clippy per `CLAUDE.md`.

## Out of scope

- Reading rows, the labels of actual objects, list queries: M6.
- Writes: M7–M9.
- The Tauri module: M10.

## Risks

- The doc and this plan are the spec. Report any ambiguity you find here
  rather than deciding it silently.
- Name matching between config and schema is exact first, then ASCII
  case-insensitive (SQLite's rule), via `Schema::table`/`Table::column`.
- Editable defaults make test expectations easy to get backwards. Each test
  states its config explicitly.

## Review round 1

The reviewer requested changes. Fix all of the following in one run.

**R1 — default values are converted by kind.**

`parse_default` (`src/rules/kinds.rs`, around lines 372–408; used in
`src/model/fields.rs`, around 449–452) picks the `DbValue` variant from the
literal's spelling. So `price REAL DEFAULT 0` becomes `Integer("0")`, and a
prefilled create form then fails `validate` with `wrongType`.

Convert by the field's resolved kind:

| Kind | Accepted literals | Becomes |
| --- | --- | --- |
| real | integer or real literal | `Real(text)` |
| text | any literal (integer, real, string) | `Text(text)` |
| integer, bool | integer literals only | `Integer` |
| duration | integer literals only | `Duration(format(n, unit))` |

- `TRUE`/`FALSE` map to `1`/`0` for integer and bool.
- `NULL` stays `Null`.
- Any other combination gives `has_default: true` and `default_value: None`.
- Every produced default must pass `validate` for its field's rule,
  ignoring bounds (a default may violate them, and then it is shown).
  Assert this in the test.

Extend `default_literals_parsed` with:

- `REAL DEFAULT 0` → `Real("0")`;
- `TEXT DEFAULT 5` → `Text("5")`;
- `INTEGER DEFAULT 'x'` → `None`;
- `INTEGER DEFAULT 1.5` → `None`;
- a duration field with `DEFAULT 90` → its canonical text.

**R2 — duplicates fail closed.**

Today:

- duplicate table entries that differ only by case keep the first and warn
  (`resolve.rs`, around 247–268);
- duplicate many-to-many entries do the same (`m2m.rs`, around 115–139);
- duplicate **field** entries are dropped with no diagnostic at all
  (`resolve.rs`, around 176).

A second entry saying `mode = "hidden"` is then ignored. Required, for all
three:

- every duplicate gets a **warning** at its position;
- if **any** of the duplicates (valid or rejected) asks for `hidden`, the
  subject is hidden;
- otherwise the subject is treated as rejected: a read-only table or field,
  a read-only relation.

Tests:

- `duplicate_table_entries_fail_closed`;
- `duplicate_field_entries_fail_closed`;
- `duplicate_m2m_entries_fail_closed`.

Each test covers both the "one says hidden" case and the "neither says
hidden" case.

**R3 — no FK view into hidden or unlisted tables.**

`ForeignKeyView.table` currently carries a hidden target's SQL name
(`views.rs`, around 110–114). Apply the corrected "Foreign keys" rule above:

- no `ForeignKeyView` unless the target has a `TableView` (listed or
  pickable);
- the column is then a plain read-only field.

Tests:

- `fk_into_hidden_table_is_plain` (no `foreign_key`, field read-only, no
  name of the hidden table anywhere in the `TableView` JSON);
- `fk_into_unlisted_junction_is_plain`.

**R4 — the `audio_length` acceptance line.** Its bounds are `"1m"`/`"4d4h"`,
the canonical form. The acceptance criterion above is corrected.

**R5 — reference doc rows** (`docs/dbmanager-config.md`; this milestone
edits it).

- Add to "Forced read-only": a FK column whose target is not a primary or
  unique key. An explicit `editable` on it is an error.
- Add to the diagnostics table:
  - `editable` on such a non-key FK: error, field read-only;
  - `multiline` on a non-text field: warning, ignored;
  - `empty_is_null` on a non-nullable or non-text field: error, field
    read-only.

**R6 — diagnostics may name hidden objects.** Stated rule: **diagnostics may
name any table or column, hidden ones included. Views and values never do.**

- Diagnostics describe the config and the schema to whoever maintains them,
  and the config file already names those columns.
- `hidden` controls what object data the user sees. It does not keep the
  schema secret.

So:

- the create-blocked diagnostic (`resolve.rs`, around 367–376) and the
  link-blocked diagnostic (`m2m.rs`, around 219–241) correctly name the
  hidden NOT NULL column;
- FK warnings may stay limited to visible tables and columns, an accepted
  choice;
- write the rule into the doc's Diagnostics section;
- add an assertion in `allow_create_blocked_inherited_warning` that the
  message names the hidden column.

**R7 — `navigable` requires a `TableView`.** This is covered by R3: a FK into
a junction that is not listed is plain, so `Model::table(target)` is always
`Some` for any `ForeignKeyView`. Assert this across the example and the R3
tests.

**R8 — pattern scanner: a leading `]`.** *Superseded by Review round 2, R2:*
a `]` right after `[` or `[^` is now an **error**, because JS `u` mode rejects
it. Use `\]` instead.

Test `pattern_scanner_leading_bracket_literal`.

**R9 — pattern scanner: more Rust/JS differences.**

Extend the scanner to **reject**, with an error at `pattern` (pattern
dropped, field read-only) and a message naming the construct:

- **Silent meaning differences:**
  - an unescaped `[` inside a class (nested classes, `[a[bc]]`);
  - POSIX classes `[[:alpha:]]`;
  - the set operators `&&`, `--` and `~~` inside a class.
- **Syntax one side rejects:**
  - inline flags `(?` followed by anything other than `:` (`(?i)`,
    `(?x:…)`);
  - `\A`, `\z`, `\Z`;
  - `\p`/`\P` in any form;
  - backreferences `\1`–`\9`;
  - any escape other than these: `\\ \^ \$ \. \* \+ \? \( \) \[ \]
    \{ \} \| \/ \-` and `\t \n \r \f \v` and `\xHH` (two hex digits).
    For example, `\@` is a JS `u`-mode SyntaxError.
- Look-around `(?=` / `(?!` / `(?<` is already caught by the inline-flag rule.
- The reference doc's pattern section lists exactly what is allowed.

Tests:

- `pattern_scanner_rejects_dialect_differences`, one case per construct;
- `pattern_scanner_allows_common_subset`: `[A-Za-z0-9._%+-]+`, `a\.b`,
  `\x41`, `(?:ab)+`, `[^\]]`, and `a{2,3}`.

Add a vector for `a\.b` (`"a.b"` → ok, `"axb"` → `patternMismatch`) to
`examples/dbmanager/validation-cases.json`.

### Accepted implementer choices (record only; do not change)

- A reverse relation is omitted when its referencing column is hidden.
- Generated columns never block create.
- A junction's rowid alias is not a link field.
- A non-key FK is forced read-only, and an explicit `editable` on it is an
  error.
- One bad name in `field_order` makes the whole key ignored.
- Diagnostic levels: `multiline` misuse is a warning, `empty_is_null` misuse
  is an error.
- An explicit `create-only` on a rowid alias is an error.
- Junction table modes control listing only.
- STRICT tables skip only the `BOOL` inference.
- FK warnings are given only for visible tables and columns.

### Acceptance criteria (review round 1)

- These tests pass, alongside all existing M5 tests and
  `shared_vectors_pass` with the new vector:
  - `default_literals_parsed` (extended);
  - `duplicate_table_entries_fail_closed`;
  - `duplicate_field_entries_fail_closed`;
  - `duplicate_m2m_entries_fail_closed`;
  - `fk_into_hidden_table_is_plain`;
  - `fk_into_unlisted_junction_is_plain`;
  - `pattern_scanner_leading_bracket_literal`;
  - `pattern_scanner_rejects_dialect_differences`;
  - `pattern_scanner_allows_common_subset`.
- `example_resolves_clean` still has zero diagnostics.
- `docs/dbmanager-config.md` has the R5 rows, the R6 rule and the R9 pattern
  list, and `doc_contains_example` passes.
- No generated type changed shape. The `ForeignKeyView` fields are
  unchanged, and only their presence changed. Generated types are current.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
  warnings` and `cargo test --workspace` pass.
- The diff goes back to the reviewer.

## Review round 2

Round 1 was approved except for two narrow gaps. Fix both in one run.

**R1 — duplicate junction entries fail closed** (`src/model/m2m.rs`,
`merge_entries` / `detect`).

When no duplicate says `hidden`, the merge returns `M2mEntry::Rejected`, and
`detect` then falls back to auto-detection. Auto-detection only finds
junctions without extra columns. So a declared junction like
`contribution` (extra columns `role`, `position`) stops being many-to-many
and becomes a listed, **editable** ordinary table.

Required:

- **Non-hidden merge:** keep the first *valid* duplicate that declares
  `columns`, or else the first valid duplicate, and force the relation's
  mode to `read-only`. The table stays a junction and is used as
  many-to-many.
- If **no** duplicate is valid, apply the single-rejected rule below.
- **Hidden merge:** when forcing `hidden`, also clear `enabled = false`, so
  the junction is still used as a hidden relation. Otherwise it would show
  as an editable ordinary table.
- **A single rejected entry for a junction.** The previous rule was "the
  relation stays as detected"; it is now fail closed:
  - If the table is auto-detectable (no extra columns), it stays
    many-to-many, read-only, as before.
  - If it is not, so the entry was needed to declare it, it becomes an
    ordinary **listed table forced read-only**. All its fields are
    read-only, and it allows no create or delete.

    The relation cannot be used safely, because its `columns` may be the
    broken key. Making it read-only follows the rule that a rejected entry
    leaves its subject read-only. It is not hidden, because the entry did
    not validly ask for that.
- Update the reference doc's Many-to-many "Checked here" paragraph to match.

Tests:

- `duplicate_m2m_entries_fail_closed` gains a `contribution` case: two
  non-hidden entries, one declaring `columns`. Assert:
  - `contribution` is many-to-many;
  - it is absent from `table_views()`;
  - both sides' `M2mView.mode` is `read-only`;
  - a warning is given per duplicate.
- A hidden merge in which one duplicate has `enabled = false` still uses the
  junction as a hidden relation.
- `rejected_declared_junction_is_read_only_table`: a single rejected
  `[many_to_many.contribution]` entry gives a listed `contribution` table
  that is read-only, with no `M2mView`s.
- `rejected_detected_junction_stays_read_only_relation`: the same for
  `book_genre`, which stays many-to-many, read-only.

**R2 — the pattern scanner, more JS `u`-mode rejections.**

The reviewer compiled anchored patterns in both engines. Rust accepts these
but JS `u` mode rejects them: `[]a]`, `[^]a]`, `a\-b` outside a class,
`a]`, `a}`.

Required, each an error at `pattern` (pattern dropped, field read-only),
with the suggestion in the message:

- a `]` straight after `[` or `[^`: suggest `\]` (this reverses round 1's
  R8);
- an unescaped `]` outside a class: suggest `\]`;
- an unescaped `}` outside a class: suggest `\}`;
- an unescaped `{` that does not start a valid `{n}`, `{n,}` or `{n,m}`
  quantifier, with ASCII digits only and `n ≤ m`: suggest `\{`;
- `\-` outside a class. Inside a class it stays allowed.

Update the doc's allowed and rejected pattern lists accordingly. Remove the
round-1 sentence that a leading `]` is a literal.

Tests:

- `pattern_scanner_rejects_dialect_differences` gains `[]a]`, `[^]a]`,
  `a\-b`, `a]`, `a}`, `a{`, `a{,3}` and `a{3,2}`.
- `pattern_scanner_allows_common_subset` gains `[a\-b]`, `\x41`, `\/`,
  `[\]]`, `a{2,3}`, `a{2}`, `a{2,}` and `\v`. The reviewer confirmed that
  both engines accept all of these.
- Rename `pattern_scanner_leading_bracket_literal` to
  `pattern_scanner_leading_bracket_rejected` and assert that it is an error.

### Acceptance criteria (review round 2)

- These tests pass, together with all round-1 tests:
  - `duplicate_m2m_entries_fail_closed` (with the `contribution` and
    hidden/`enabled` cases);
  - `rejected_declared_junction_is_read_only_table`;
  - `rejected_detected_junction_stays_read_only_relation`;
  - the extended `pattern_scanner_rejects_dialect_differences` and
    `pattern_scanner_allows_common_subset`;
  - `pattern_scanner_leading_bracket_rejected`.
- `example_resolves_clean` still gives zero diagnostics. `doc_contains_example`
  passes, and the doc's Many-to-many and pattern sections match this round.
- No generated type changes shape.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
  warnings` and `cargo test --workspace` pass.
- The diff goes back to the reviewer.

