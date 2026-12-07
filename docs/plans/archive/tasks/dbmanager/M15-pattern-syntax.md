# M15 — Allow the full Rust `regex` syntax in config patterns

Status: done (archived). Previous status: implemented and reviewed on the branch (b2acb4c, follow-up 7a4dfa5), not yet merged to main. Previous status: in review (corrected 2026-12-03, see the note below; approved 2026-11-21; new that day: the human decided to lift every
old Rust/JavaScript pattern restriction, since only Rust validates now; the
TypeScript validation mirror is dropped)
Project: dbmanager   Depends on: M5 (landed)

**Corrected 2026-12-03 (planner, after the review of the first M15
commit, b2acb4c).** This plan said a pattern that does not compile gives the
resolver's "`pattern` does not compile" error, with only the pattern
dropped. That is wrong for every config the user writes: the **config
parser** checks it first. `read_field` in `crates/fm-dbmanager/src/config/raw.rs`
calls `check_pattern` (`config/validate.rs`), and on failure reports
"`pattern` is not a valid regular expression: …"; any error inside a field
entry makes it `FieldEntry::Rejected`, so the **whole field entry** is
rejected (its `display_name`, `help`, `mode` and every other key are lost)
and the field is read-only. The resolver's own compile check in
`model/fields.rs` stays as a guard, reached only by a hand-built
`FieldConfig` (as `pattern_compile_failure_is_read_only` does). The
follow-up therefore does exactly this:

1. `docs/dbmanager-config.md`, the diagnostics table (about line 585):
   the row "`pattern` does not compile (alone or anchored) | error |
   pattern dropped; field read-only" is wrong. Remove it (the row "unknown
   key, wrong type, invalid value (any rule above) … entry rejected" already
   covers it, since the error list above names the pattern), or reword its
   effect to "field entry rejected; field read-only". Prefer removing it.
2. `docs/dbmanager-config.md`, the "Pattern syntax" paragraph (about line
   340): replace "otherwise it is an **error** (the pattern is dropped and
   the field is read-only)" with wording that the field entry is rejected,
   as for the other errors in the list above (the field is read-only, and
   none of the entry's other keys apply), or point to that list.
3. `docs/dbmanager-config.md`, the error list (about line 330): the item
   reads "a `pattern` that Rust's `regex` crate cannot compile, on its own
   or anchored;".
4. `crates/fm-dbmanager/src/model/tests.rs`, `pattern_must_compile_alone`:
   besides the `compile_anchored` asserts, run `pattern_model("a)|(b")`
   and assert exactly one error diagnostic, `rule.pattern` `None` and
   mode `ReadOnly` (as `pattern_that_does_not_compile_is_error` does).
5. Optional: remove the double blank line before "## Kinds" in
   `docs/dbmanager-config.md`.

Everything else in this plan stands. Where the text below says "the
existing 'does not compile' error" for a config, read "the parser's
'not a valid regular expression' error, field entry rejected".

## Goal

Accept any pattern that Rust's `regex` crate compiles (anchored) in a
field's `pattern` in the Database Manager config, removing the
"common subset" scanner and its warning, and document the full Rust syntax
as the pattern dialect.

## Context

The config overlay (`crates/fm-dbmanager/src/model/`) resolves each field's
`pattern`. `model/rule.rs` has `PatternScan` and `scan_pattern`, which keep
a pattern inside the common subset of Rust `regex` and JavaScript `RegExp`
(`u` flag), because a TypeScript mirror of validation was planned to run
while the user typed. That mirror is dropped: the app is now the native
GPUI app, whose Database Manager draft
(`crates/filemanager/src/tools/dbmanager/draft.rs`) calls
`fm_dbmanager::rules::validate` directly. The human
decided to lift **all** of those restrictions: the full Rust `regex` syntax
is allowed.

What exists:

- `model/fields.rs` (around line 322): for a text field, `scan_pattern`
  runs first; a `problem` is an **error** (`` `pattern` <problem> ``,
  pattern dropped, field read-only); otherwise the anchored form
  `^(?:<pattern>)$` must compile (`regex::Regex::new`), else the error
  "`pattern` does not compile: …"; then `scan.dot` adds the **warning** about
  an unescaped `.` and JavaScript.
- `model/rule.rs`: `PatternScan`, `SHORTHAND_HINT`, `differs`, `escape`,
  `quantifier_len`, `note`, `scan_pattern` (and `real_text`, unrelated:
  keep it).
- `config/validate.rs` (`check_pattern`, around line 240, called from
  `config/raw.rs`) and `rules/validate.rs` (around line 233) compile the
  same anchored form; they stay.
- Tests in `model/tests.rs`: `pattern_shorthand_rejected`,
  `pattern_dot_warns`, `pattern_scanner_leading_bracket_rejected`,
  `pattern_scanner_rejects_dialect_differences`,
  `pattern_scanner_allows_common_subset` (the last two call `scan_pattern`
  directly) and any other test asserting a scanner error or the dot warning.
  `pattern_compile_failure_is_read_only` asserts the compile error; it
  stays.
- `docs/dbmanager-config.md`: the "Pattern dialect" paragraphs (about lines
  337–370: the common subset, "Rejected, and why", the `.` warning), the
  sentence at about line 330, and the diagnostics-table rows at about lines
  605–607.

### What to change

- `model/fields.rs`: drop the scanner call and the dot warning. A text
  field's `pattern` is accepted when the anchored form compiles; otherwise
  the existing "does not compile" error applies, unchanged.
- **Anchoring stays sound:** without the scanner, a pattern such as
  `a)|(b` could compile only once wrapped (`^(?:a)|(b)$`) and lose its
  anchoring. Also require that the pattern compiles **on its own**
  (unanchored); if it does not, give the same "does not compile" error. Do
  this in `model/fields.rs` and in `config/validate.rs` if that module
  reports compile errors too (one shared helper, e.g. `rules::compile_anchored(pattern) -> Result<Regex, String>`,
  used by all three call sites).
- `model/rule.rs`: delete `PatternScan`, `SHORTHAND_HINT`, `differs`,
  `escape`, `quantifier_len`, `note` and `scan_pattern`; keep `real_text`.
  Update the module doc comment.
- `docs/dbmanager-config.md`: replace "Pattern dialect" with: the pattern is
  Rust `regex` syntax (link `https://docs.rs/regex/latest/regex/#syntax`),
  anchored as `^(?:pattern)$`, and the field's whole value must match. Say
  plainly that the shorthand classes are **Unicode-aware** (`\d` matches any
  Unicode decimal digit, for example Arabic-Indic digits; `\w` and `\s` are
  Unicode; `\b` is a Unicode word boundary) and that `[0-9]`, `[A-Za-z0-9_]`
  and `[ \t\r\n]` give the ASCII sets; that `.` matches any character except
  `\n`; that look-around and back-references are not supported by Rust's
  `regex` and therefore do not compile. Replace the three diagnostics rows
  with none: the general "invalid value (any rule above) … entry
  rejected" row covers a pattern that does not compile (corrected
  2026-12-03, see the note at the top). Remove every mention of JavaScript
  and of the common subset from the document.
- `examples/dbmanager/example.toml` and `validation-cases.json` need no
  change unless a case asserts a scanner error; if one does, update it and
  say so.
- This only loosens (apart from the anchoring guard, which rejects only
  patterns that never anchored correctly): every config that was valid stays
  valid and means the same.

### Rules that bind this task

- `fm-dbmanager` has no UI dependency; fmt clean; clippy pedantic
  `-D warnings`; scoped `#[expect]` only.
- Nothing here touches `crates/filemanager`: no app type or copy names the
  scanner or the dot warning.

## Files

Edit: `crates/fm-dbmanager/src/model/{rule.rs,fields.rs,tests.rs}`,
`crates/fm-dbmanager/src/config/validate.rs` and
`crates/fm-dbmanager/src/rules/{mod.rs,validate.rs}` (only for the shared
compile helper), `docs/dbmanager-config.md`.

Do not touch: other modules, `docs/plans/`.

## Acceptance criteria

- Configs with `pattern = '\d{4}'`, `'(?i)abc'`, `'\p{Greek}+'`,
  `'[[:alpha:]]+'`, `'[a-z&&[^aeiou]]+'`, `'a.b'`, `'\Aab\z'`,
  `'[]a]'` (if Rust compiles it) resolve with **no** diagnostic, and the
  field stays editable.
- `(?=a)`, `\1` and `a)|(b` each give exactly one error (the parser's
  "not a valid regular expression"), and the field is read-only with no
  pattern (the whole field entry rejected).
- `validate` with `\d{4}` accepts `"2024"` and `"٢٠٢٤"` and rejects `"20a4"`.
- `docs/dbmanager-config.md` contains no "JavaScript" and no "common
  subset"; it documents the Unicode meaning of the shorthand classes.
- `cargo test -p fm-dbmanager`, `cargo test --workspace`,
  `cargo fmt --all --check`,
  `cargo clippy --workspace --exclude fm-shoot --all-targets -- -D warnings`
  and `cargo clippy -p fm-shoot --all-targets -- -D warnings` pass.

## Tests proving completion

In `model/tests.rs`:

- `pattern_full_rust_syntax_allowed` (one case per construct above).
- `pattern_shorthand_is_unicode_aware` (through `validate`).
- `pattern_that_does_not_compile_is_error` (look-around, back-reference).
- `pattern_must_compile_alone` (`a)|(b`: `compile_anchored` refuses it,
  and `pattern_model("a)|(b")` has exactly one error, pattern `None`,
  `ReadOnly`).
- `pattern_dot_has_no_warning`.
- The removed tests (`pattern_shorthand_rejected`, `pattern_dot_warns`,
  `pattern_scanner_leading_bracket_rejected`,
  `pattern_scanner_rejects_dialect_differences`,
  `pattern_scanner_allows_common_subset`, and any other) are listed in the
  PR.

## Out of scope

- Any other config rule; the UI.

## Risks

- A new config using `\d` accepts non-ASCII digits; the docs say so and
  show `[0-9]`.
- The "compiles alone" guard rejects a pattern that compiled before only
  because of the wrapping; such a pattern never matched as its author meant.
  Name any example config affected (none is expected).
