//! A value without an editor shows no bound hint; the config's help stays.

use super::*;

const ISBN_HELP: &str = "13 digits, starting 978 or 979.";

/// No bound hint ("1 to 10000", "up to 200 characters") in any of `hints`.
fn no_bounds(b: &super::super::values::Body, only: &[&str]) {
    for f in b
        .fields
        .iter()
        .filter(|f| only.contains(&f.column.as_str()))
    {
        let hint = f.hint.clone().unwrap_or_default();
        assert!(
            !hint.contains(" to ")
                && !hint.contains("character")
                && !hint.contains("at least")
                && !hint.contains("at most")
                && !hint.contains("Leave"),
            "{}: {hint}",
            f.column
        );
    }
}

#[gpui::test]
fn read_only_values_show_no_bounds(cx: &mut TestAppContext) {
    // An existing book: ISBN is create-only, so it has no editor and keeps
    // only its help; pages and title keep their bounds.
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    let b = body(vcx, &host);
    assert!(field(&b, "isbn").editor.is_none());
    assert_eq!(field(&b, "isbn").hint.as_deref(), Some(ISBN_HELP));
    assert_eq!(
        field(&b, "pages").hint.as_deref(),
        Some("1 to 10000 \u{b7} Leave empty for not set")
    );
}

#[gpui::test]
fn read_only_table_shows_no_bounds(cx: &mut TestAppContext) {
    let config = |c: &str| {
        c.replacen(
            "[tables.book]\n",
            "[tables.book]\nmode = \"read-only\"\n",
            1,
        )
    };
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &config);
    let b = body(vcx, &host);
    assert!(b.fields.iter().all(|f| f.editor.is_none()));
    no_bounds(&b, &["pages", "title", "price"]);
    assert_eq!(field(&b, "isbn").hint.as_deref(), Some(ISBN_HELP));
}

#[gpui::test]
fn read_only_values_keep_help(cx: &mut TestAppContext) {
    let config = |c: &str| {
        c.replacen(
            "[tables.book.fields.pages]\n",
            "[tables.book.fields.pages]\nmode = \"read-only\"\nhelp = \"Counted by the printer.\"\n",
            1,
        )
    };
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &config);
    let b = body(vcx, &host);
    assert!(field(&b, "pages").editor.is_none());
    assert_eq!(
        field(&b, "pages").hint.as_deref(),
        Some("Counted by the printer.")
    );
}

/// Every link field of every checklist row of the open object, as hints.
fn link_hints(vcx: &mut VisualTestContext, host: &Host) -> Vec<(String, Option<String>)> {
    host.model
        .read_with(vcx, |m, _| super::super::checklist::read(m))
        .iter()
        .flat_map(|s| s.rows.iter())
        .filter_map(|r| r.link.as_ref())
        .flat_map(|l| l.fields.iter())
        .map(|f| (f.column.clone(), f.hint.clone()))
        .collect()
}

#[gpui::test]
fn read_only_junction_shows_no_position_bound(cx: &mut TestAppContext) {
    // The read-only contribution table: Position is configured 1 to 99.
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    resize(vcx, &host, 1366.0, 800.0);
    host.model
        .update(vcx, |m, cx| m.choose_table("contribution", cx));
    idle(vcx, &host);
    let key = host.model.read_with(vcx, |m, _| {
        m.list_state("contribution")
            .and_then(|l| l.page.as_ref())
            .and_then(|p| p.items.first())
            .map(|i| i.key.clone())
            .expect("a contribution")
    });
    host.model
        .update(vcx, |m, cx| m.open_object("contribution", key, cx));
    idle(vcx, &host);
    let b = body(vcx, &host);
    let position = field(&b, "position");
    assert!(position.editor.is_none());
    assert_eq!(position.hint, None, "no 1 to 99 under a read-only value");
}

#[gpui::test]
fn read_only_database_shows_no_bounds(cx: &mut TestAppContext) {
    use super::tooltips_frame::ReadOnlyDb;
    let (host, vcx) = open_with(cx, DbmanagerFixture::Loaded, |inner| {
        Box::new(ReadOnlyDb(inner))
    });
    idle(vcx, &host);
    resize(vcx, &host, 1366.0, 800.0);
    host.model.update(vcx, |m, cx| m.choose_table("book", cx));
    idle(vcx, &host);
    let key = host.model.read_with(vcx, |m, _| {
        m.list_state("book")
            .and_then(|l| l.page.as_ref())
            .and_then(|p| p.items.first())
            .map(|i| i.key.clone())
            .expect("a book")
    });
    host.model
        .update(vcx, |m, cx| m.open_object("book", key, cx));
    idle(vcx, &host);
    let b = body(vcx, &host);
    assert!(b.fields.iter().all(|f| f.editor.is_none()));
    no_bounds(&b, &["pages", "title", "price"]);
    assert_eq!(field(&b, "isbn").hint.as_deref(), Some(ISBN_HELP));
    assert!(link_hints(vcx, &host).iter().all(|(_, h)| h.is_none()));
}
