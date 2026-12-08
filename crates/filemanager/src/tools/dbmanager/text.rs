//! The Database Manager's copy. The views import every string from here. The
//! error sentences are plain; a later UI task may adjust wording, not
//! meaning. The backend's own `message` is shown beside them as detail.

use std::fmt::Write as _;

use fm_dbmanager::config::{ConfigDiagnostic, ConfigStatus};
use fm_dbmanager::config::{FieldMode, TableMode};
use fm_dbmanager::model::{FieldView, TableView};
use fm_dbmanager::rules::{FieldIssue, FieldIssueCode, FieldKind};
use fm_dbmanager::session::ValueProblem;
use fm_dbmanager::tool::{DbmanagerError, DbmanagerErrorKind, DbmanagerSnapshot};
use fm_ui::text::Keys;

/// Copy for an error nothing is known about (a panicked backend call).
pub const UNEXPECTED: &str = "Something went wrong. See Details.";

// ---- the page ----

pub const TITLE: &str = "Database Manager";
pub const LOADING: &str = "Loading";
pub const DETAILS: &str = "Details";
pub const OPEN: &str = "Open database…";
pub const RELOAD: &str = "Reload";
pub const CLOSE: &str = "Close database";
pub const BACK: &str = "Back";
pub const FORWARD: &str = "Forward";
/// The accessible name of the table-nav listbox.
pub const TABLES_LABEL: &str = "Tables";
/// The name of the tables place in "Back to ..." and "Forward to ...".
pub const TABLES_PLACE: &str = "Tables";
/// The breadcrumb separator drawn between crumbs.
pub const CRUMB_SEPARATOR: &str = "/";
pub const NO_DATABASE_OPEN: &str = "No database is open.";

// ---- the empty state ----

pub const EMPTY_TITLE: &str = "No database is open";
pub const EMPTY_HINT: &str = "Open a SQLite database file, or drop one on the window.";

// ---- the drop ----

pub const DROP_LABEL: &str = "Drop one database file";
pub const REASON_SAVING: &str = "Wait for the save to finish";
/// Why Save is refused while the conflict panel is up.
pub const REASON_CONFLICT: &str = "Resolve the conflict first.";
/// Why Save is refused while a link conflict's re-read is in flight.
pub const REASON_LINK_CHECK: &str = "Checking the link that changed\u{2026}";
/// Why Save is refused while the delete confirmation is up.
pub const REASON_DELETE: &str = "Finish or cancel the delete first.";

// ---- the file dialog ----

pub const FILTER_DATABASE: &str = "SQLite database";
pub const FILTER_ALL: &str = "All files";

// ---- the config's status ----

/// `missing`: the app-wide config does not exist.
pub const CONFIG_MISSING: &str =
    "No config file: everything is editable unless the database prevents it.";
/// The config differs from what was loaded and the app could not say more.
pub const CONFIG_CHANGED: &str = "The config changed on disk.";

/// The config's status line, when it has one: the missing notice or the
/// fail-closed reason. `None` for a config that loaded.
#[must_use]
pub fn config_notice(s: &DbmanagerSnapshot) -> Option<String> {
    if let Some(reason) = &s.config_fail_closed {
        return Some(config_fail_closed(reason));
    }
    match s.config.status {
        ConfigStatus::Missing => Some(CONFIG_MISSING.to_owned()),
        ConfigStatus::FailClosed => Some(config_fail_closed("the config cannot be used")),
        ConfigStatus::Loaded => None,
    }
}

/// The fail-closed reason as a sentence.
#[must_use]
pub fn config_fail_closed(reason: &str) -> String {
    let reason = reason.trim().trim_end_matches('.');
    format!("Everything is read-only: {reason}.")
}

// ---- read-only reasons ----

pub const TABLE_READ_ONLY: &str = "This table is read-only in the config.";
pub const TABLE_PICKABLE: &str =
    "This table is only used to pick from and link to. It cannot be changed here.";
pub const CONFIG_UNUSABLE: &str = "Everything is read-only because the config cannot be used.";

/// What a many-to-many table listed by default is, as a sentence.
#[must_use]
pub fn junction_read_only(a: &str, b: &str, heading_a: &str, heading_b: &str) -> String {
    format!(
        "Links between {a} and {b}. Change them under {heading_a} in {a}, or under {heading_b} in {b}."
    )
}

/// The database file's reason, as a sentence.
#[must_use]
pub fn database_read_only(reason: &str) -> String {
    let reason = reason.trim().trim_end_matches('.');
    format!("This database is read-only: {reason}.")
}

/// Why nothing in `table` can be changed, if so. The database's own reason
/// comes first, then the config's; a junction listed by default says which
/// two tables it links.
#[must_use]
pub fn table_read_only_reason(s: &DbmanagerSnapshot, table: &TableView) -> Option<String> {
    if let Some(reason) = &s.read_only_reason {
        return Some(database_read_only(reason));
    }
    if s.config_fail_closed.is_some() {
        return Some(CONFIG_UNUSABLE.to_owned());
    }
    if let Some(l) = table.link_table.as_ref().filter(|l| l.listed_by_default) {
        return Some(junction_read_only(
            &l.sides[0],
            &l.sides[1],
            &l.side_headings[0],
            &l.side_headings[1],
        ));
    }
    match table.mode {
        TableMode::Editable => None,
        TableMode::ReadOnly | TableMode::Hidden => Some(TABLE_READ_ONLY.to_owned()),
        TableMode::Pickable => Some(TABLE_PICKABLE.to_owned()),
    }
}

// ---- announcements ----

/// The last path component. Handles both separators.
#[must_use]
pub fn file_name(path: &str) -> &str {
    match path.rsplit(['\\', '/']).next() {
        Some(last) if !last.is_empty() => last,
        _ => path,
    }
}

/// A database opened.
#[must_use]
pub fn opened_sentence(display: &str) -> String {
    format!("Opened {}.", file_name(display))
}

pub const CLOSED_SENTENCE: &str = "Database closed.";
pub const RELOADED_SENTENCE: &str = "Config and database reloaded.";

// ---- errors ----

/// The config's fixed location, named in the `ConfigNotDroppable` sentence.
const UNKNOWN_CONFIG_LOCATION: &str = "a fixed location that could not be determined";

/// User-facing copy for an error. `config_location` is the config's display
/// path, for `ConfigNotDroppable`.
#[must_use]
pub fn error_message(e: &DbmanagerError, config_location: Option<&str>) -> String {
    use DbmanagerErrorKind as K;
    let fixed: &str = match e.kind {
        K::NoDatabase => "No database is open. Open a database file first.",
        K::NotAbsolute => {
            "Enter the full path, starting with the drive letter, for example C:\\."
        }
        K::NotAFile => "No file was found at this path.",
        K::DatabaseUnreadable => {
            "This file could not be opened as a SQLite database. Check that it is a database and that it is not damaged."
        }
        K::OpenerFailed => "The file could not be opened with your default program. See Details.",
        K::ConfigNotDroppable => {
            return format!(
                "That is a config file. The Database Manager reads its config from {} and you cannot choose another here. Drop a database file instead.",
                config_location.unwrap_or(UNKNOWN_CONFIG_LOCATION)
            );
        }
        K::DropAmbiguous => "Drop one database file at a time. Nothing was changed.",
        K::UnknownTable => "That table is not in this database any more. Reload the database.",
        K::UnknownObject => OBJECT_GONE,
        K::UnknownRelation => "That list is not available here. Reload the database.",
        K::NotEditable => "This cannot be changed with the current settings. Nothing was changed.",
        K::ValidationFailed => {
            "Some values are not valid. Nothing was changed. Fix the marked fields and save again."
        }
        K::Conflict => {
            "This item was changed by someone else after you opened it. Nothing was changed. Review the current values."
        }
        K::SchemaChanged => {
            "The structure of the database changed. Reload the database to continue."
        }
        K::ConfigChangedOnDisk => {
            "The config changed on disk and was reloaded. Nothing was changed. Check your changes and save again."
        }
        K::DatabaseReadOnly => "This database is read-only. Nothing was changed.",
        K::Busy => "The database is in use by another program. Try again in a moment.",
        K::BackupFailed => {
            "A backup of the database could not be made first, so nothing was saved. Nothing was changed."
        }
        K::ImpactChanged => {
            "What this delete affects changed. Nothing was deleted. Review it and confirm again."
        }
        K::DeleteBlocked => {
            "Other data depends on this item, so it cannot be deleted. Nothing was deleted."
        }
        K::ConstraintFailed => "The database refused the change. Nothing was changed.",
        K::Io => "The database could not be read or written. See Details.",
    };
    fixed.to_owned()
}

// ---- editing ----

pub const NOT_SET: &str = "Not set";
pub const YES: &str = "Yes";
pub const NO: &str = "No";
/// A picked reference whose label is not known.
pub const REFERENCE_UNNAMED: &str = "Selected";
pub const SET_AUTOMATICALLY: &str = "Set automatically";
pub const DATABASE_DEFAULT: &str = "Database default";
pub const SAVE: &str = "Save";
pub const DISCARD_CHANGES: &str = "Discard changes";
pub const SAVED_SENTENCE: &str = "Saved.";
pub const TRY_AGAIN: &str = "Try again";
pub const SHOW_MORE: &str = "Show more";

/// The announcement after a create.
#[must_use]
pub fn created_sentence(label: &str) -> String {
    format!("Created {label}.")
}

/// The button that starts a new object: "New <objectName>", else "New".
#[must_use]
pub fn new_button(object_name: Option<&str>) -> String {
    match object_name {
        Some(name) if !name.trim().is_empty() => format!("New {}", name.trim()),
        _ => "New".to_owned(),
    }
}

/// The new-object sheet's title: "New <objectName>", else "New object".
#[must_use]
pub fn new_title(object_name: Option<&str>) -> String {
    match object_name {
        Some(name) if !name.trim().is_empty() => format!("New {}", name.trim()),
        _ => "New object".to_owned(),
    }
}

// ---- leaving a dirty draft ----

pub const LEAVE_TITLE: &str = "Discard unsaved changes?";
pub const LEAVE_KEEP: &str = "Keep editing";
pub const LEAVE_DISCARD: &str = "Discard changes";

/// The leave dialog's body.
#[must_use]
pub fn leave_body(label: &str) -> String {
    format!("Your changes to \u{201c}{label}\u{201d} are not saved. If you leave now, they are discarded.")
}

/// The close guard's one item.
#[must_use]
pub fn unsaved_item(label: &str) -> String {
    format!("Database Manager: your changes to \u{201c}{label}\u{201d} are not saved.")
}

// ---- the conflict panel ----

pub const CONFLICT_REAPPLY: &str = "Re-apply my changes";
pub const CONFLICT_DISCARD: &str = "Discard my changes";

#[must_use]
pub fn conflict_title(label: &str) -> String {
    format!(
        "\u{201c}{label}\u{201d} was changed by another program after you opened it. Nothing was saved."
    )
}

#[must_use]
pub fn conflict_yours(value: &str) -> String {
    format!("Yours: {value}")
}

#[must_use]
pub fn conflict_now(value: &str) -> String {
    format!("Now: {value}")
}

/// "N other fields changed too" (singular for one).
#[must_use]
pub fn conflict_others(n: usize) -> String {
    if n == 1 {
        "1 other field changed too".to_owned()
    } else {
        format!("{n} other fields changed too")
    }
}

// ---- notices ----

/// The backup notice's sentence, without its path.
pub const BACKUP_SAVED: &str = "A backup of the database was saved first.";
/// The starter notice's sentence, without its path.
pub const STARTER_CREATED: &str = "Created a starter config.";

/// The backup notice: the first write of the session took a backup.
#[must_use]
pub fn backup_notice(path: &str) -> String {
    format!("A backup of the database was saved first: {path}")
}

pub const CONFIG_RELOADED: &str = "The config was reloaded.";
pub const CONFIG_CHANGED_WHILE_EDITING: &str =
    "The config changed while you were editing and was reloaded. Nothing was saved. Check your changes and save again.";

fn dropped_sentence(dropped: &[String]) -> String {
    format!(
        "These changes no longer apply and were removed: {}.",
        dropped.join(", ")
    )
}

/// The reload notice, with the removed fields when there are any.
#[must_use]
pub fn config_reloaded(dropped: &[String]) -> String {
    if dropped.is_empty() {
        CONFIG_RELOADED.to_owned()
    } else {
        format!("The config was reloaded. {}", dropped_sentence(dropped))
    }
}

/// Edit config created the starter file.
#[must_use]
pub fn starter_created(display: &str) -> String {
    format!("Created a starter config at {display}.")
}

/// The notice after a save was refused because the config changed.
#[must_use]
pub fn config_changed_while_editing(dropped: &[String]) -> String {
    if dropped.is_empty() {
        CONFIG_CHANGED_WHILE_EDITING.to_owned()
    } else {
        format!(
            "{CONFIG_CHANGED_WHILE_EDITING} {}",
            dropped_sentence(dropped)
        )
    }
}

/// The draft was dropped after a reload because its object is gone.
#[must_use]
pub fn config_reloaded_gone(label: &str) -> String {
    format!(
        "The config was reloaded. \u{201c}{label}\u{201d} is no longer available, so your changes to it were discarded."
    )
}

// ---- many-to-many links ----

pub const LINK_WILL_BE_ADDED: &str = "Will be added";
pub const LINK_WILL_BE_REMOVED: &str = "Will be removed";
pub const LINK_EDITED: &str = "Link edited";
pub const LINK_UNDO: &str = "Undo";
pub const LINK_REAPPLY: &str = "Re-apply my change";
pub const LINK_DISCARD: &str = "Discard it";

/// "3 linked" (also "1 linked", "0 linked": no plural form).
#[must_use]
pub fn linked_count(linked: u64) -> String {
    format!("{linked} linked")
}

/// The non-zero staged parts, "2 to add \u{b7} 1 to remove \u{b7} 1 edited",
/// or `None` when all are zero.
#[must_use]
pub fn link_changes(to_add: usize, to_remove: usize, to_update: usize) -> Option<String> {
    let mut parts = Vec::new();
    if to_add > 0 {
        parts.push(format!("{to_add} to add"));
    }
    if to_remove > 0 {
        parts.push(format!("{to_remove} to remove"));
    }
    if to_update > 0 {
        parts.push(format!("{to_update} edited"));
    }
    (!parts.is_empty()).then(|| parts.join(" \u{b7} "))
}

/// The counts line: "3 linked", then the staged parts after a middle dot
/// ("2 linked \u{b7} 2 to add \u{b7} 1 to remove \u{b7} 1 edited").
///
/// Only the view tests' `Section::counts_line` and the copy test use this; the
/// views draw `linked_count` and `link_changes`.
#[must_use]
pub fn link_counts(linked: u64, to_add: usize, to_remove: usize, to_update: usize) -> String {
    let mut line = linked_count(linked);
    if let Some(c) = link_changes(to_add, to_remove, to_update) {
        let _ = write!(line, " \u{b7} {c}");
    }
    line
}

// U15-U16: sheet sections and linked objects (M21)

/// The heading of the sheet's own-values section.
pub const FIELDS_HEADING: &str = "Fields";

/// The chip on the Fields section: "1 edited", "3 edited".
#[must_use]
pub fn edited_count(n: usize) -> String {
    format!("{n} edited")
}

/// The heading of the group of staged link changes the checklist page does
/// not show.
#[must_use]
pub fn off_page_heading(n: usize) -> String {
    format!("Unsaved changes not shown below ({n})")
}

/// The old value of an edited link field: "Was: translator".
#[must_use]
pub fn was_value(old: &str) -> String {
    format!("Was: {old}")
}

/// Tooltip of the undo control of a staged add.
#[must_use]
pub fn undo_add_tooltip(label: &str) -> String {
    format!("Undo adding {label}")
}

/// Tooltip of the undo control of a staged removal.
#[must_use]
pub fn undo_remove_tooltip(label: &str) -> String {
    format!("Undo removing {label}")
}

/// Tooltip of the undo control of a staged link edit.
#[must_use]
pub fn undo_edit_tooltip(label: &str) -> String {
    format!("Undo the edits to {label}\u{2019}s link")
}

/// The middle dot alone between the parts of the save bar (the view spaces it).
pub const SAVE_BAR_SEPARATOR: &str = "\u{b7}";

/// One part of the save bar: "Fields 1", "Genres 2".
#[must_use]
pub fn section_changes(section: &str, n: usize) -> String {
    format!("{section} {n}")
}

/// Tooltip of a save bar part: "Go to Genres (2 unsaved changes)".
#[must_use]
pub fn go_to_section_tooltip(section: &str, n: usize) -> String {
    format!("Go to {section} ({})", unsaved_count(n))
}

/// The save bar's text: "3 unsaved changes \u{b7} Fields 1 \u{b7} Genres 2".
#[must_use]
pub fn unsaved_summary(total: usize, parts: &[(String, usize)]) -> String {
    let mut line = unsaved_count(total);
    for (name, n) in parts {
        let _ = write!(line, " \u{b7} {}", section_changes(name, *n));
    }
    line
}

/// The heading of the Linked objects section.
pub const LINKED_OBJECTS_HEADING: &str = "Linked objects";
/// The note under the Linked objects heading.
pub const LINKED_OBJECTS_NOTE: &str = "Objects connected to this one. Open one to go to it.";
/// The note when a group is shown "via" a field.
pub const LINKED_OBJECTS_NOTE_VIA: &str = "Objects connected to this one. Open one to go to it. A group \u{201c}via\u{201d} a field is changed on the other object\u{2019}s sheet.";
/// The trigger that opens the editor of a relation with no links yet.
pub const ADD_LINK_TO: &str = "Add link to\u{2026}";
/// Tooltip of the Add link to\u{2026} trigger.
pub const ADD_LINK_TOOLTIP: &str = "Pick a list with no links yet to add its first link";

/// The title of a viewing group: "Genres \u{b7} 3 linked".
#[must_use]
pub fn m2m_group_title(heading: &str, linked: u64) -> String {
    format!("{heading} \u{b7} {}", linked_count(linked))
}

/// The button that opens a viewing group's editor.
pub const EDIT_LINKS: &str = "Edit links";

/// Tooltip of Edit links.
#[must_use]
pub fn edit_links_tooltip(heading: &str) -> String {
    format!("Add, remove or change {heading} links")
}

/// The button that closes an editing group.
pub const LINKS_DONE: &str = "Done";

/// Tooltip of Done.
#[must_use]
pub fn links_done_tooltip(heading: &str) -> String {
    format!("Close the {heading} list")
}

/// Tooltip of Done while it is refused.
#[must_use]
pub fn links_done_blocked(heading: &str) -> String {
    format!("Save or undo the {heading} changes first")
}

/// Shown before Save when unticking a link that has link fields.
#[must_use]
pub fn removal_with_fields(parts: &[(String, String)]) -> String {
    let list: Vec<String> = parts.iter().map(|(n, v)| format!("{n} {v}")).collect();
    format!("Will be removed with its fields: {}.", list.join(", "))
}

/// The section notice after a save met a changed link.
#[must_use]
pub fn link_conflict(label: &str) -> String {
    format!(
        "{label}\u{2019}s link was changed by another program. Nothing was saved. Your change to it was set aside."
    )
}

pub const LINK_ALREADY_LINKED: &str = "That link already exists, so there was nothing to add.";
pub const LINK_ALREADY_GONE: &str = "That link is already gone, so there was nothing to remove.";
pub const LINK_ALREADY_APPLIED: &str = "That link already has your values.";

// ---- delete ----

pub const DELETE: &str = "Delete";
pub const DELETE_CHECKING: &str = "Checking\u{2026}";
pub const DELETE_DELETING: &str = "Deleting\u{2026}";
pub const DELETE_CLOSE: &str = "Close";
pub const DELETE_DISCARDS_DRAFT: &str = "Your unsaved changes to it are discarded.";
pub const DELETE_BLOCKED_GENERIC: &str = "This object cannot be deleted.";
pub const DELETE_IMPACT_CHANGED: &str = "What this delete affects changed. Review it again.";
pub const DELETE_CONFIG_RELOADED: &str =
    "The config changed and was reloaded. Review the delete again.";
pub const DELETE_HAS_TRIGGERS: &str =
    "This database has triggers on the affected tables. They may change more than is listed here.";
pub const DELETE_TRUNCATED: &str = "The list is cut short: more rows are affected than are listed.";

#[must_use]
pub fn delete_title(label: &str) -> String {
    format!("Delete \u{201c}{label}\u{201d}?")
}

#[must_use]
pub fn delete_blocked_title(label: &str) -> String {
    format!("\u{201c}{label}\u{201d} cannot be deleted")
}

/// "Deleted “label” and N related rows." (singular for one, "at least" when
/// the impact was cut short), then the backup line when this delete took the
/// session's backup.
#[must_use]
pub fn deleted_notice(label: &str, related: u64, at_least: bool, backup: Option<&str>) -> String {
    let mut s = format!("Deleted \u{201c}{label}\u{201d}");
    if related > 0 {
        let least = if at_least { "at least " } else { "" };
        let rows = if related == 1 { "row" } else { "rows" };
        let _ = write!(s, " and {least}{related} related {rows}");
    }
    s.push('.');
    if let Some(path) = backup {
        s.push(' ');
        s.push_str(&backup_notice(path));
    }
    s
}

/// The sheet's notice after a delete met a changed object.
#[must_use]
pub fn delete_conflict(label: &str) -> String {
    format!(
        "\u{201c}{label}\u{201d} was changed by another program. Nothing was deleted. Review it and try again."
    )
}

/// One impact group's line. A group heading and its lines stay separate
/// elements in the view (heading, then one line per item); views do not join
/// them, so no function composes them.
/// Visible groups name the objects and the foreign
/// key: "2 objects in Books (via Author): Dune, Emma"; a set-null group says
/// "3 objects in Loans will have Member cleared: …"; a hidden table
/// gives `2 rows in audit_log (via author_id)`. Samples are listed after a
/// colon, with "and N more" when the count is larger than the sample.
#[must_use]
pub fn impact_line(g: &fm_dbmanager::session::ImpactGroup) -> String {
    use fm_dbmanager::session::OnDeleteAction as A;
    let least = if g.truncated { "at least " } else { "" };
    let (count, table, via) = (g.count, &g.table_display_name, &g.via);
    let mut line = if g.hidden {
        let rows = if count == 1 { "row" } else { "rows" };
        format!("{least}{count} {rows} in {table} (via {via})")
    } else {
        let (noun, plural) = if g.links {
            ("link", "links")
        } else {
            ("object", "objects")
        };
        let noun = if count == 1 { noun } else { plural };
        match g.action {
            A::SetNull => format!("{least}{count} {noun} in {table} will have {via} cleared"),
            A::SetDefault => {
                format!("{least}{count} {noun} in {table} will have {via} reset to its default")
            }
            A::Cascade | A::Restrict | A::NoAction if g.links => {
                format!("{least}{count} {noun} in {table}")
            }
            A::Cascade | A::Restrict | A::NoAction => {
                format!("{least}{count} {noun} in {table} (via {via})")
            }
        }
    };
    if !g.hidden && !g.sample.is_empty() {
        line.push_str(": ");
        line.push_str(&g.sample.join(", "));
        let shown = g.sample.len() as u64;
        if count > shown {
            let _ = write!(line, ", {}", and_n_more(count - shown));
        }
    }
    line
}

// ---- the view's labels, config line and problems ----

pub const RECENT: &str = "Recent";
pub const READ_ONLY: &str = "Read-only";
pub const CONFIG_LABEL: &str = "Config:";
/// The header's backup line label (the file name follows in mono).
pub const BACKUP_LABEL: &str = "Backup:";
/// The config line when the location is unknown.
pub const CONFIG_NO_LOCATION: &str = "the location could not be determined";
pub const SEVERITY_ERROR: &str = "Error";
pub const SEVERITY_WARNING: &str = "Warning";

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// "Config: 2 errors, 1 warning. Entries with errors are read-only."
#[must_use]
pub fn problems_summary(errors: usize, warnings: usize) -> String {
    let mut parts = Vec::new();
    if errors > 0 {
        parts.push(count(errors, "error", "errors"));
    }
    if warnings > 0 {
        parts.push(count(warnings, "warning", "warnings"));
    }
    let mut line = format!("Config: {}.", parts.join(", "));
    if errors > 0 {
        line.push_str(" Entries with errors are read-only.");
    }
    line
}

/// Where a diagnostic is: "Line 12, column 3", or "Table book, field isbn".
/// Empty when it has no position.
#[must_use]
pub fn position(d: &ConfigDiagnostic) -> String {
    match (d.line, d.col, d.table.as_deref(), d.column.as_deref()) {
        (Some(line), Some(col), _, _) => format!("Line {line}, column {col}"),
        (Some(line), None, _, _) => format!("Line {line}"),
        (None, _, Some(table), Some(field)) => format!("Table {table}, field {field}"),
        (None, _, Some(table), None) => format!("Table {table}"),
        _ => String::new(),
    }
}

// ---- M12f: the copy the remaining views quote ----

// U3: navigator, lists, location bar, sheet shell

pub const NO_TABLES: &str = "This database has no tables to show. The config may hide them.";
pub const CLEAR_SEARCH: &str = "Clear search";
pub const CHOOSE_OBJECT: &str = "Choose an object from the list.";
pub const CHOOSE_OBJECT_OR_NEW: &str = "Choose an object from the list, or create a new one.";
/// The sheet's line for an object that vanished; also the `UnknownObject`
/// error copy (one source).
pub const OBJECT_GONE: &str = "This object no longer exists. Another program may have deleted it.";
pub const LOOKUP_SUFFIX: &str = "(lookup)";
pub const LOOKUP_TABLE: &str = "Lookup table";
pub const PREVIOUS_PAGE: &str = "Previous page";
pub const NEXT_PAGE: &str = "Next page";
/// The muted line for later loads; `LOADING` stays the plain "Loading".
pub const LOADING_MORE: &str = "Loading\u{2026}";

/// A list with no objects. The list's error sentence has no string of its
/// own: views use `error_message(&err, None)` with `TRY_AGAIN`.
#[must_use]
pub fn list_empty(table: &str) -> String {
    format!("{table} has no objects yet.")
}

#[must_use]
pub fn list_no_match(text: &str) -> String {
    format!("No objects match \u{201c}{text}\u{201d}.")
}

/// "26\u{2013}50 of 312".
#[must_use]
pub fn page_range(first: u64, last: u64, total: u64) -> String {
    format!("{first}\u{2013}{last} of {total}")
}

#[must_use]
pub fn table_crumb(name: &str) -> String {
    format!("Table: {name}")
}

/// "Table: <name> (lookup)". Views never join copy.
#[must_use]
pub fn table_crumb_lookup(name: &str) -> String {
    format!("{} {LOOKUP_SUFFIX}", table_crumb(name))
}

#[must_use]
pub fn search_placeholder(table: &str) -> String {
    format!("Search {table}")
}

#[must_use]
pub fn back_tooltip(place: &str) -> String {
    format!("Back to {place}")
}

#[must_use]
pub fn forward_tooltip(place: &str) -> String {
    format!("Forward to {place}")
}

#[must_use]
pub fn breadcrumb(table: &str, object: &str) -> String {
    format!("{table} {CRUMB_SEPARATOR} {object}")
}

// U4: object sheet, read

pub const HINT_SEPARATOR: &str = " \u{b7} ";
pub const HINT_LEAVE_EMPTY: &str = "Leave empty for not set";
pub const MISSING_OBJECT: &str = "Missing object";
pub const OTHER_FIELDS_CAN_BE_SAVED: &str = "Other fields can still be saved.";
/// The tag on a key field.
pub const KEY_TAG: &str = "Key";
/// The tag on a create-only field.
pub const SET_WHEN_CREATED_TAG: &str = "Set when created";

/// The title of one reverse group: "Books \u{b7} via Author \u{b7} 2". Only
/// groups with a count above 0 are drawn.
#[must_use]
pub fn refby_title(table: &str, via: &str, count: u64) -> String {
    let sep = HINT_SEPARATOR;
    format!("{table}{sep}via {via}{sep}{count}")
}

/// What a field's hint line says. Build it with [`HintParts::read`] and
/// override fields with struct update syntax.
#[derive(Clone, Copy, Debug, Default)]
pub struct HintParts<'a> {
    /// The config's help text. It is trimmed, and blank help is left out.
    pub help: Option<&'a str>,
    /// The bounds, as the rule holds them (already formatted, e.g. "1m").
    pub min: Option<&'a str>,
    pub max: Option<&'a str>,
    pub max_length: Option<u32>,
    /// The duration unit's name ("minutes"). Set only by the editors (U5);
    /// the read view leaves it `None`, so it shows no unit.
    pub duration_unit: Option<&'a str>,
    /// Ends the line with "Leave empty for not set".
    pub leave_empty: bool,
}

impl<'a> HintParts<'a> {
    /// The parts the sheet shows for `field`. `editable_table` is false
    /// when the table or the database is read-only.
    #[must_use]
    pub fn read(field: &'a FieldView, editable_table: bool) -> Self {
        let leave_empty = editable_table
            && field.mode == FieldMode::Editable
            && field.rule.nullable
            && field.foreign_key.is_none()
            && !matches!(field.kind, FieldKind::Bool | FieldKind::Blob);
        Self {
            help: field.help.as_deref(),
            min: field.rule.min.as_deref(),
            max: field.rule.max.as_deref(),
            max_length: field.rule.max_length,
            duration_unit: None,
            leave_empty,
        }
    }
}

/// One link value in a viewing list: the field name as configured, then the
/// value as the read view formats it ("role: Editor").
#[must_use]
pub fn linked_value(name: &str, value: &str) -> String {
    format!("{name}: {value}")
}

/// The values line of a viewing list item: the parts joined with
/// `HINT_SEPARATOR`; `None` when there are none.
#[must_use]
pub fn linked_values_line(parts: &[String]) -> Option<String> {
    (!parts.is_empty()).then(|| parts.join(HINT_SEPARATOR))
}

/// The hint line: the parts that are present, joined with `HINT_SEPARATOR`;
/// `None` when no part is.
#[must_use]
pub fn hint_line(parts: &HintParts<'_>) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(help) = parts.help.map(str::trim).filter(|h| !h.is_empty()) {
        out.push(help.to_owned());
    }
    match (parts.min, parts.max) {
        (Some(min), Some(max)) => out.push(hint_range(min, max)),
        (Some(min), None) => out.push(hint_at_least(min)),
        (None, Some(max)) => out.push(hint_at_most(max)),
        (None, None) => {}
    }
    if let Some(n) = parts.max_length {
        out.push(hint_up_to_chars(n));
    }
    if let Some(unit) = parts.duration_unit {
        out.push(duration_hint(unit));
    }
    if parts.leave_empty {
        out.push(HINT_LEAVE_EMPTY.to_owned());
    }
    (!out.is_empty()).then(|| out.join(HINT_SEPARATOR))
}

/// The problem line under a field. `other_fields` appends "Other fields
/// can still be saved." (the view passes true for the sheet's first problem
/// when the table is editable).
#[must_use]
pub fn problem_line(
    problem: ValueProblem,
    kind: FieldKind,
    raw: &str,
    other_fields: bool,
) -> String {
    let mut line = problem_message(problem, kind, raw);
    if other_fields {
        line.push(' ');
        line.push_str(OTHER_FIELDS_CAN_BE_SAVED);
    }
    line
}

#[must_use]
pub fn hint_range(min: &str, max: &str) -> String {
    format!("{min} to {max}")
}

#[must_use]
pub fn hint_at_least(min: &str) -> String {
    format!("at least {min}")
}

#[must_use]
pub fn hint_at_most(max: &str) -> String {
    format!("at most {max}")
}

#[must_use]
pub fn hint_up_to_chars(n: u32) -> String {
    format!("up to {n} characters")
}

#[must_use]
pub fn bytes(n: u64) -> String {
    format!("{n} bytes")
}

#[must_use]
pub fn open_object_label(label: &str, table: &str) -> String {
    format!("Open {label} in {table}")
}

#[must_use]
pub fn show_n_more(n: u32) -> String {
    format!("Show {n} more")
}

/// The sentence for a stored value that does not fit its field. `kind` is
/// the field's kind (for the wrong-type wording) and `raw` the stored value
/// as shown.
#[must_use]
pub fn problem_message(problem: ValueProblem, kind: FieldKind, raw: &str) -> String {
    match problem {
        ValueProblem::WrongType => {
            let what = match kind {
                FieldKind::Integer => "a whole number",
                FieldKind::Real => "a number",
                FieldKind::Bool => "a yes/no value",
                FieldKind::Duration => "a duration",
                FieldKind::Text | FieldKind::Blob | FieldKind::Any => "text",
            };
            format!("The stored value is not {what}: {raw}.")
        }
        ValueProblem::NotBool => {
            format!("Stored value is {raw}, not 0 or 1. Tick or clear the box to replace it.")
        }
        ValueProblem::OutOfBounds => "The stored value is outside this field's limits.".to_owned(),
        ValueProblem::DanglingReference => format!("Refers to a missing object ({raw})."),
    }
}

// U5: field editors

pub const CLEAR: &str = "Clear";
pub const EDITED: &str = "Edited";

/// Where an issue shows, for the wording that differs by place.
#[derive(Clone, Copy, Debug, Default)]
pub struct IssueContext<'a> {
    /// The field is a reference (a picker).
    pub reference: bool,
    /// The issue is on a link field of a many-to-many link.
    pub link_level: bool,
    /// The duration unit's name, for `notDuration` ("minutes").
    pub unit: Option<&'a str>,
    /// The config's help for a pattern, for `patternMismatch`.
    pub pattern_help: Option<&'a str>,
}

/// The sentence for one field issue.
#[must_use]
pub fn issue_message(issue: &FieldIssue, ctx: &IssueContext<'_>) -> String {
    use FieldIssueCode as C;
    let limit = issue.limit.as_deref().unwrap_or_default();
    match issue.code {
        C::Required if ctx.reference => "Choose an object.".to_owned(),
        C::Required => "Enter a value.".to_owned(),
        C::WrongType => "This kind of value can't be entered here.".to_owned(),
        C::NotInteger => "Enter a whole number, like 42.".to_owned(),
        C::NotReal => "Enter a number, like 3.5.".to_owned(),
        C::NotBool => "Tick or clear the box.".to_owned(),
        C::NotDuration => format!(
            "Enter a duration like 1h30m or 1h 30m, or a number of {}.",
            ctx.unit.unwrap_or("units")
        ),
        C::DurationPrecision => format!("Must be whole {limit}."),
        C::BelowMin => format!("Must be at least {limit}."),
        C::AboveMax => format!("Must be at most {limit}."),
        C::TooShort if limit == "1" => "Can't be empty.".to_owned(),
        C::TooShort => format!("Must be at least {limit} characters."),
        C::TooLong => format!("Must be at most {limit} characters."),
        C::PatternMismatch => match ctx.pattern_help.map(str::trim).filter(|h| !h.is_empty()) {
            Some(help) => format!("Doesn't match the expected format: {help}."),
            None => "Doesn't match the expected format.".to_owned(),
        },
        C::NotAllowed if ctx.link_level => issue.message.clone(),
        C::NotAllowed => "Choose one of the listed values.".to_owned(),
        C::Unique => "Another object already has this value.".to_owned(),
        C::ReferenceMissing if ctx.link_level => "This object no longer exists.".to_owned(),
        C::ReferenceMissing => "The chosen object no longer exists. Choose another.".to_owned(),
        C::NotEditable => "This field can't be changed.".to_owned(),
        C::UnknownField => "This field is no longer available. Reload to continue.".to_owned(),
    }
}

#[must_use]
pub fn char_counter(n: u32, max: u32) -> String {
    format!("{n} / {max}")
}

#[must_use]
pub fn clear_field(field: &str) -> String {
    format!("Set {field} to Not set")
}

#[must_use]
pub fn stored_not_allowed(value: &str) -> String {
    format!("Stored: {value} (not allowed)")
}

#[must_use]
pub fn duration_hint(unit: &str) -> String {
    format!("Like 1h30m or 1h 30m. A plain number counts {unit}.")
}

// U6: save bar, conflicts

pub const NO_UNSAVED_CHANGES: &str = "No unsaved changes";
pub const SAVING: &str = "Saving\u{2026}";
/// The heading of the error summary above the fields after a refused save.
pub const ERROR_SUMMARY_HEADING: &str = "Nothing was saved. Fix the problems below and save again.";

#[must_use]
pub fn unsaved_count(n: usize) -> String {
    count(n, "unsaved change", "unsaved changes")
}

/// One line of the error summary.
#[must_use]
pub fn field_issue_line(field: &str, message: &str) -> String {
    format!("{field}: {message}")
}

// U7: reference picker

pub const CHANGE: &str = "Change\u{2026}";
pub const CHOOSE: &str = "Choose\u{2026}";
/// The tooltip of a reference field's Change… button, from the target
/// table's noun rule: "Choose another author" when the target has an
/// `object_name`, else "Choose another object in Authors".
#[must_use]
pub fn change_reference_tooltip(object_name: Option<&str>, table: &str) -> String {
    match object_name {
        Some(name) if !name.trim().is_empty() => format!("Choose another {}", name.trim()),
        _ => format!("Choose another object in {table}"),
    }
}

/// The tooltip of a reference field's button when no object is chosen:
/// "Choose the author" when the target has an `object_name`, else "Choose an
/// object in Authors".
#[must_use]
pub fn choose_reference_tooltip(object_name: Option<&str>, table: &str) -> String {
    match object_name {
        Some(name) if !name.trim().is_empty() => format!("Choose the {}", name.trim()),
        _ => format!("Choose an object in {table}"),
    }
}

pub const PICKER_NO_MATCH: &str = "No objects match";

/// The picker's and the checklist's empty line (the list's own is
/// `list_empty`).
#[must_use]
pub fn table_empty(table: &str) -> String {
    format!("{table} has no objects.")
}

// U8: create

pub const CREATE: &str = "Create";
pub const CREATING: &str = "Creating\u{2026}";
pub const REQUIRED: &str = "Required";
/// The sheet's line for a new-object place whose table can no longer
/// create objects (a reload, or Back/Forward, after creating was turned off).
pub const CREATE_NOT_ALLOWED: &str = "New objects can no longer be created in this table.";
pub const NOT_SAVED_YET: &str = "Not saved yet";

/// The New button's tooltip (what it opens); the button adds the shortcut
/// through `.shortcut(..)`.
#[must_use]
pub fn new_object_tooltip(table: &str) -> String {
    format!("Open a blank form for a new object in {table}")
}

// U9: many-to-many checklist

pub const LINKED_ONLY: &str = "Linked only";
pub const LINKED: &str = "Linked";
pub const OPEN_ACTION: &str = "Open";
pub const NOTHING_LINKED_YET: &str = "Nothing is linked yet.";

/// "No objects in Genres match": the table name as given.
#[must_use]
pub fn checklist_no_match(table: &str) -> String {
    format!("No objects in {table} match")
}

// U10: link fields

pub const SET_WHEN_LINKED: &str = "Set when linked";

#[must_use]
pub fn link_field_label(field: &str, label: &str) -> String {
    format!("{field} for {label}")
}

// U11: delete

pub const DELETE_ELLIPSIS: &str = "Delete\u{2026}";
pub const ALSO_DELETED: &str = "Also deleted";
pub const LINKS_REMOVED: &str = "Links removed";
pub const REFERENCE_CLEARED: &str = "Reference cleared";
pub const REFERENCE_RESET: &str = "Reference reset to its default";
pub const NOT_SHOWN_IN_TOOL: &str = "Not shown in this tool";
pub const LINKS_DATA_LOST: &str = "The values stored on these links are lost.";
pub const THROUGH_ABOVE: &str = "(through the objects above)";
/// The blocked delete dialog's first heading: the groups that block it.
pub const BLOCKING_DELETE: &str = "Blocking the delete";
/// After a blocking group reached through other objects (depth 2 or
/// more): those objects are in the list below it.
pub const THROUGH_BELOW: &str = "(through the objects listed below)";
pub const TRIGGERS_WARNING: &str =
    "This database has triggers. They may change or delete more than is listed here.";
pub const IF_IT_COULD_BE_DELETED: &str = "If it could be deleted, this would also happen:";
pub const DELETE_BLOCKED_DESCRIPTION: &str = "Other objects still reference it, and the database does not allow deleting it while they do. Change or delete those first.";
pub const NOTHING_REFERENCES_IT: &str = "Nothing else references it.";

fn delete_first_sentence(table: &str, other_rows: u64) -> String {
    if other_rows == 0 {
        format!("This deletes it from {table}.")
    } else {
        let rows = if other_rows == 1 { "row" } else { "rows" };
        format!("This deletes it from {table} and changes {other_rows} other {rows}.")
    }
}

/// The confirmation's description before the session's backup exists.
#[must_use]
pub fn delete_description(table: &str, other_rows: u64) -> String {
    format!(
        "{} A backup of the database is saved first.",
        delete_first_sentence(table, other_rows)
    )
}

/// The same, once the session already has its backup.
#[must_use]
pub fn delete_description_backup_exists(table: &str, other_rows: u64, file: &str) -> String {
    format!(
        "{} This session's backup is {file}.",
        delete_first_sentence(table, other_rows)
    )
}

#[must_use]
pub fn at_least(n: u64) -> String {
    format!("at least {n}")
}

#[must_use]
pub fn and_n_more(n: u64) -> String {
    format!("and {n} more")
}

// U12: keyboard, Edit config

pub const EDIT_CONFIG: &str = "Edit config";
pub const KEYBOARD_SHORTCUTS: &str = "Keyboard shortcuts";

// ---- the shortcuts help ----

/// One row of the shortcuts list, as copy.
pub type ShortcutRow = fm_ui::text::ShortcutText;

pub const OPEN_KEYS: Keys = &[&["Ctrl", "O"]];
pub const RELOAD_KEYS: Keys = &[&["F5"], &["Ctrl", "R"]];
pub const EDIT_CONFIG_KEYS: Keys = &[&["Ctrl", "E"]];
pub const SHOW_PROBLEMS_KEYS: Keys = &[&["F8"]];
pub const SAVE_KEYS: Keys = &[&["Ctrl", "S"]];
pub const NEW_KEYS: Keys = &[&["Ctrl", "N"]];
pub const SEARCH_KEYS: Keys = &[&["Ctrl", "F"]];
pub const BACK_KEYS: Keys = &[&["Alt", "Left"]];
pub const FORWARD_KEYS: Keys = &[&["Alt", "Right"]];
pub const PANES_KEYS: Keys = &[&["F6"], &["Shift", "F6"]];
pub const LIST_KEYS: Keys = &[&["Up"], &["Down"], &["Home"], &["End"]];
pub const PAGE_KEYS: Keys = &[&["PageUp"], &["PageDown"]];
pub const OPEN_ITEM_KEYS: Keys = &[&["Enter"]];
pub const DELETE_KEYS: Keys = &[&["Delete"]];
pub const ESCAPE_KEYS: Keys = &[&["Esc"]];

/// The shortcuts list, in the keyboard map's order.
pub const SHORTCUTS: [ShortcutRow; 15] = [
    ShortcutRow {
        keys: OPEN_KEYS,
        action: "Open database\u{2026}",
        when: "Always",
        dev_only: false,
    },
    ShortcutRow {
        keys: RELOAD_KEYS,
        action: "Reload",
        when: "A database is open",
        dev_only: false,
    },
    ShortcutRow {
        keys: EDIT_CONFIG_KEYS,
        action: "Edit config",
        when: "Developer mode is on",
        dev_only: true,
    },
    ShortcutRow {
        keys: SHOW_PROBLEMS_KEYS,
        action: "Show config problems",
        when: "The config has problems",
        dev_only: false,
    },
    ShortcutRow {
        keys: SAVE_KEYS,
        action: "Save (Create on a new object)",
        when: "The sheet has unsaved changes",
        dev_only: false,
    },
    ShortcutRow {
        keys: NEW_KEYS,
        action: "New object",
        when: "The table allows creating",
        dev_only: false,
    },
    ShortcutRow {
        keys: SEARCH_KEYS,
        action: "Search objects",
        when: "The table is searchable",
        dev_only: false,
    },
    ShortcutRow {
        keys: BACK_KEYS,
        action: "Back",
        when: "There is an earlier place",
        dev_only: false,
    },
    ShortcutRow {
        keys: FORWARD_KEYS,
        action: "Forward",
        when: "There is a later place",
        dev_only: false,
    },
    ShortcutRow {
        keys: PANES_KEYS,
        action: "Move between Tables, Objects and the sheet",
        when: "A database is open",
        dev_only: false,
    },
    ShortcutRow {
        keys: LIST_KEYS,
        action: "Move in the table list and the object list",
        when: "Focus is in a list",
        dev_only: false,
    },
    ShortcutRow {
        keys: PAGE_KEYS,
        action: "Previous or next page",
        when: "Focus is in the object list or a checklist",
        dev_only: false,
    },
    ShortcutRow {
        keys: OPEN_ITEM_KEYS,
        action: "Open the focused table or object",
        when: "Focus is on a list item",
        dev_only: false,
    },
    ShortcutRow {
        keys: DELETE_KEYS,
        action: "Delete the focused object\u{2026}",
        when: "Focus is on an object and the table allows deleting",
        dev_only: false,
    },
    ShortcutRow {
        keys: ESCAPE_KEYS,
        action: "Undo the edit in the focused field, or close the picker or a menu",
        when: "A changed field, an open picker or a menu has focus",
        dev_only: false,
    },
];

/// The sidebar item's tooltip.
pub const NAV_TOOLTIP: &str = "View and edit the objects in a SQLite database";

// M24: tooltips and the reasons that follow them (the views compose them
// with `fm_ui::text::button_tooltip`; none ends with a period).

pub const OPEN_TOOLTIP: &str = "Choose a SQLite database file to open";
pub const RECENT_TOOLTIP: &str = "Open a database you used recently";
pub const RELOAD_TOOLTIP: &str = "Read the config and the database again";
pub const CLOSE_TOOLTIP: &str = "Close the open database";
pub const EDIT_CONFIG_TOOLTIP: &str = "Open the config in your editor (a starter if none)";
pub const BUSY_RETRY_TOOLTIP: &str = "Send the refused request again";
pub const SCHEMA_RELOAD_TOOLTIP: &str = "Read the changed database structure";
pub const CONFIG_RELOAD_TOOLTIP: &str = "Read the changed config now";
pub const PROBLEMS_WHAT: &str = "the config's problems";
pub const TABLES_WHAT: &str = "the list of tables";
pub const NO_BACK: &str = "Nothing to go back to";
pub const NO_FORWARD: &str = "Nothing to go forward to";
pub const LIST_RETRY_TOOLTIP: &str = "Read this page of the list again";
pub const CLEAR_SEARCH_TOOLTIP: &str = "Empty the search and list every object";
pub const PREVIOUS_PAGE_TOOLTIP: &str = "Show the previous page of objects";
pub const NEXT_PAGE_TOOLTIP: &str = "Show the next page of objects";
pub const FIRST_PAGE: &str = "This is the first page";
pub const LAST_PAGE: &str = "This is the last page";
pub const GONE_BACK_TOOLTIP: &str = "Go back to where you were";
pub const CREATE_CLOSED_BACK_TOOLTIP: &str = "Leave this form; nothing was created";
pub const SHEET_RETRY_TOOLTIP: &str = "Read this object again";
pub const DELETE_TOOLTIP: &str = "See what deleting this object affects, then confirm";
pub const SAVE_TOOLTIP: &str = "Write every change on this sheet in one step";
pub const DISCARD_TOOLTIP: &str = "Put every field and link back as stored";
pub const CREATE_TOOLTIP: &str = "Add the new object to the database";
pub const CANCEL_NEW_TOOLTIP: &str = "Close the form without creating anything";
pub const REAPPLY_TOOLTIP: &str = "Keep your values over the newer stored ones";
pub const DISCARD_MINE_TOOLTIP: &str = "Drop your values and show the stored ones";
pub const DELETE_CONFIRM_TOOLTIP: &str = "Delete it and everything listed above";
pub const DELETE_CANCEL_TOOLTIP: &str = "Close without deleting anything";
pub const DELETE_CLOSE_TOOLTIP: &str = "Close this message";
pub const LEAVE_DISCARD_TOOLTIP: &str = "Drop the unsaved changes and go on";
pub const LEAVE_KEEP_TOOLTIP: &str = "Stay here with your changes kept";
pub const PICKER_RETRY_TOOLTIP: &str = "Search again";
pub const PICKER_MORE_TOOLTIP: &str = "Add the next objects to this list";
pub const LIST_WHAT: &str = "this list";
pub const LIST_READ_RETRY_TOOLTIP: &str = "Read this list again";
pub const LINK_REAPPLY_TOOLTIP: &str = "Stage your change to this link again";
pub const LINK_DISCARD_TOOLTIP: &str = "Drop your change to this link";
pub const SUMMARY_ITEM_TOOLTIP: &str = "Go to this field";

/// The tooltip of a recent database's entry.
#[must_use]
pub fn open_recent_tooltip(path: &str) -> String {
    format!("Open {path}")
}

/// The tooltip of a breadcrumb's table.
#[must_use]
pub fn crumb_tooltip(table: &str) -> String {
    format!("Show the list of {table}")
}

/// The tooltip of a picker's "show more" button.
#[must_use]
pub fn show_more_tooltip(n: u32) -> String {
    if n == 1 {
        "Add 1 more object to this list".to_owned()
    } else {
        format!("Add {n} more objects to this list")
    }
}
