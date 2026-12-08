# U3 — Database Manager: no bound hints under values that cannot be edited

Status: done (archived). Landed in PR #71 (f728564, squash-merged to main 2026-12-08). Previous status: approved by the user on 2026-12-08 (AskUserQuestion: "Approve (Recommended)"). Its rule was decided by the user on
2026-12-08: keep the config's `help` line; drop only the generated range and
length hints on values that cannot be edited.
Project: critique-backlog   Depends on: U2 of this project (landed: both
edit the Database Manager's field rows and view tests; start from green
view tests). No model or copy change.

## Goal

A field row whose value the user cannot edit shows no range, "at least",
"at most" or "up to N characters" hint; the config's help text stays.

## Context

The critique of the final renders (2026-12-08) found bound hints under
values the user cannot change: the read-only `contribution` junction's
position reads "1 to 99" (a bound), and an existing book's ISBN (set when
created) reads "13 digits, starting 978 or 979." (that line is the
example config's `help` for ISBN, not a bound). A bound tells the user what they may type; under a
value they cannot type into, it is noise.

Today (`crates/filemanager/src/tools/dbmanager/view/values.rs`):

```rust
fn hint(f: &FieldView, editable_table: bool, editor: bool) -> Option<String> {
    text::hint_line(&text::HintParts {
        duration_unit: editor.then(|| f.rule.unit.map(DurationUnit::name)).flatten(),
        ..text::HintParts::read(f, editable_table)
    })
}
```

`text::HintParts` (`crates/filemanager/src/tools/dbmanager/text.rs`, the
backend's; not edited here) has `help`, `min`, `max`, `max_length`,
`duration_unit` and `leave_empty`; `HintParts::read` fills them from the
field and gates only `leave_empty` on editability. `text::hint_line` joins
the present parts with `text::HINT_SEPARATOR`.

**The rule (decided by the user, 2026-12-08):** when the row
has no editor (`editor == false`: a read-only table or database, a
read-only field, a create-only field on an existing object, a lookup
object), the hint carries only `help`: set `min`, `max` and `max_length` to
`None` with struct update syntax in `hint`. A row with an editor keeps
every part (including the create form's create-only fields). The config's `help` stays, as
`docs/dbmanager-config.md` promises ("`help` | a short line always shown
under the field"); the example's ISBN help ("13 digits, starting 978 or
979.") therefore still shows under an existing book's ISBN. The database
default cue (`editor_hint_row` in `view/field_row.rs`) is untouched.
Link fields (`view/link_fields.rs`, `hints`): if a link field without an
editor can show a bound hint, apply the same rule there.

Where the help line sits: at the value cell's edge, as every hint does.
U2 (landed before this task) moves plain values right by the input's text
inset, but hints, problem lines and issue lines stay at the cell edge,
under an input's left border, by the ui-designer's ruling (H2). Do not
inset the help line.

The ui-designer recorded this rule (H3, 2026-12-08) without change.

No new token. No copy change.

Rules (`CLAUDE.md`): views use the model's and text's public API only (the
change is in the view's use of `HintParts`); `cargo fmt` clean and clippy
pedantic with `-D warnings`.

## Files

Edit: `crates/filemanager/src/tools/dbmanager/view/values.rs` (`hint`),
possibly `view/link_fields.rs`, and the view tests:
`view/tests.rs` (`hint_line_from_text` builds its expectation from
`HintParts::read`; it must apply the same rule) and a new or existing child
module under `view/tests/`.
Do not edit: `text.rs`, `model.rs`, the scenarios.

## Skill

Run `impeccable context` once and read the skill's
`reference/craft-floor.md` before editing. Extend the established world; no
`shape`. Then `/impeccable critique` of `dbmanager-junction`, `dbmanager-object` and
`dbmanager-readonly-config` from the branch's `windows-build` run.

## Acceptance criteria

- On the example's `contribution` object (read-only table) the Position row
  shows no "1 to 99".
- On an existing book, ISBN (create-only, no editor) shows only its
  config help, "13 digits, starting 978 or 979." (no bound part); on the
  create form, ISBN keeps its whole hint.
- An editable field (`pages` on an existing book) keeps
  "1 to 10000 · Leave empty for not set".
- A read-only field with `help` in the config keeps the help text alone.
- With the database opened read-only, no field shows a bound hint.

## Tests proving completion

- `hint_line_from_text` updated to the rule;
- new tests `read_only_values_show_no_bounds` (contribution's position, the
  existing book's ISBN, the read-only database) and
  `read_only_values_keep_help` (inline config with `help` on a read-only
  field).
- Run: `cargo test -p filemanager dbmanager`, then `cargo test --workspace`,
  `cargo fmt --all --check`,
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`.

## States covered

Editable object, create form, read-only table, read-only database,
create-only field before and after create, a field with help only.

## Out of scope

The hint copy itself; the problem lines; the manual images (refreshed by
the project's last task).
