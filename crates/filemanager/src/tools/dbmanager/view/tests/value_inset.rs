//! Plain values start where an input's text starts. The tests read the text's
//! own box (`db-value-text-<column>`), inside the inset wrapper, so they fail
//! if the inset is removed.

use super::*;

use super::super::reference::PLAIN_INSET;
use super::super::values::Value;
use fm_ui::theme::tokens::SPACE_3;

fn near(a: gpui::Pixels, b: gpui::Pixels, what: &str) {
    assert!((a - b).abs() <= px(0.5), "{what}: {a:?} vs {b:?}");
}

/// Where an input's text starts: its left edge plus `PLAIN_INSET`.
fn input_text(cx: &mut VisualTestContext, column: &'static str) -> gpui::Pixels {
    bounds(cx, column).left() + px(PLAIN_INSET)
}

#[gpui::test]
fn plain_values_start_at_input_text(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "book");
    tall(vcx, &host);
    draw(vcx);
    let want = input_text(vcx, "db-edit-title");
    // Unset Author, and the automatic id.
    for name in ["db-value-text-author_id", "db-value-text-id"] {
        near(bounds(vcx, name).left(), want, name);
    }
}

#[gpui::test]
fn reference_link_text_starts_at_input_text(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    let want = input_text(vcx, "db-edit-title");
    // The link's text: its left, the button's border and padding.
    let link = bounds(vcx, "db-follow-author_id").left() + px(SPACE_3 + 1.0);
    near(link, want, "link text");
}

#[gpui::test]
fn staged_reference_does_not_jump(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "book");
    tall(vcx, &host);
    draw(vcx);
    let want = input_text(vcx, "db-edit-title");
    near(
        bounds(vcx, "db-value-text-author_id").left(),
        want,
        "Not set",
    );
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    near(
        bounds(vcx, "db-value-text-author_id").left(),
        want,
        "the staged label",
    );
}

#[gpui::test]
fn struck_old_value_starts_at_input_text(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    let want = input_text(vcx, "db-edit-title");
    near(
        bounds(vcx, "db-ref-was-author_id").left(),
        want,
        "the struck old value",
    );
    near(
        bounds(vcx, "db-value-text-author_id").left(),
        want,
        "the group",
    );
}

#[gpui::test]
fn read_only_plain_values_start_at_input_text(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ReadonlyConfig);
    resize(vcx, &host, 1366.0, 1200.0);
    host.model.update(vcx, |m, cx| m.choose_table("book", cx));
    idle(vcx, &host);
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("book")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.first())
                .map(|i| i.key.clone())
        })
        .expect("a book");
    host.model
        .update(vcx, |m, cx| m.open_object("book", key, cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    let b = body(vcx, &host);
    let mut seen = 0;
    for f in &b.fields {
        let plain = matches!(
            f.value,
            Value::Label(_)
                | Value::Bytes(_)
                | Value::NotSet
                | Value::Automatic(_)
                | Value::Missing(_)
        );
        if !plain {
            continue;
        }
        let cell = bounds(vcx, leak(format!("db-field-value-{}", f.column))).left();
        let text = bounds(vcx, leak(format!("db-value-text-{}", f.column))).left();
        near(text, cell + px(PLAIN_INSET), &f.column);
        seen += 1;
    }
    assert!(seen > 0, "the read-only book has a plain value");
}

#[gpui::test]
fn defaults_hints_and_checkbox_keep_their_place(cx: &mut TestAppContext) {
    let config = |c: &str| {
        format!(
            "{c}\n[tables.gizmo.fields.kind]\nallowed = [ {{ value = \"a\", label = \"Alpha\" }}, {{ value = \"b\", label = \"Beta\" }} ]\n\
             [tables.gizmo.fields.flag]\ntype = \"bool\"\n\
             [tables.gizmo.fields.n]\nmode = \"read-only\"\nhelp = \"Counted by the database\"\n"
        )
    };
    let (host, vcx) = open_table(
        cx,
        "gizmo",
        "CREATE TABLE gizmo (id INTEGER PRIMARY KEY, \
         kind TEXT DEFAULT (lower('A')) CHECK (kind IN ('a','b')), \
         flag INTEGER DEFAULT (1+0) NOT NULL, note TEXT DEFAULT (lower('X')), \
         n INTEGER NOT NULL DEFAULT 5)",
        &config,
    );
    click(vcx, "db-new");
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    let edge = |vcx: &mut VisualTestContext, column: &str| {
        bounds(vcx, leak(format!("db-field-value-{column}"))).left()
    };
    // A known default reads as a plain value.
    near(
        bounds(vcx, "db-value-text-n").left(),
        edge(vcx, "n") + px(PLAIN_INSET),
        "known default",
    );
    // A hint under a read-only row stays at the cell edge, a plain value's
    // text 9 px right of it.
    near(
        bounds(vcx, "db-hint-n").left(),
        edge(vcx, "n"),
        "hint under a plain value",
    );
    // The checkbox editor is a control: its box stays at the cell edge.
    near(
        bounds(vcx, "db-edit-flag").left(),
        edge(vcx, "flag"),
        "checkbox",
    );
    // The hint under a select, and the checkbox, stay at the cell edge.
    near(
        bounds(vcx, "db-default-cue-kind").left(),
        edge(vcx, "kind"),
        "hint",
    );
    near(
        bounds(vcx, "db-default-cue-flag").left(),
        edge(vcx, "flag"),
        "hint",
    );
}
