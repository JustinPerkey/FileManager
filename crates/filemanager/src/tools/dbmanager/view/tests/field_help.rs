//! View tests of the field help (U18): a field's config `tooltip` is a dashed
//! underline under its label, the help on hover, and a tip above the label
//! while the field has focus. The example config sets one on `book.pages` and
//! on `contribution.role`.

use super::*;

use super::super::checklist::{self, Section};
use crate::tools::dbmanager::fixtures::FixtureEnv;

const CONTRIB: &str = "m2m:contribution";
const PAGES_LABEL: &str = "db-field-help-pages";
const PAGES_TIP: &str = "db-field-help-pages-tip";

/// Draws twice (a focus change shows on the second), each as a new frame, so
/// the probe holds only what is drawn now.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| {
            fm_ui::probe::begin_frame();
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

/// The tip `name` is drawn in the latest frame.
fn shown(name: &str) -> bool {
    fm_ui::probe::bounds(name).is_some()
}

fn book(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    (host, vcx)
}

/// The config's tooltip of `column`, as the model reads it.
fn help_of(vcx: &mut VisualTestContext, host: &Host, column: &str) -> String {
    field(&body(vcx, host), column)
        .tooltip
        .clone()
        .unwrap_or_else(|| panic!("no tooltip on {column}"))
}

fn focus_column(vcx: &mut VisualTestContext, host: &Host, column: &'static str) {
    vcx.update(|window, cx| {
        host.view
            .update(cx, |v, cx| v.focus_field(column, window, cx));
    });
    draw(vcx);
}

#[gpui::test]
fn label_with_help_is_underlined(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    assert!(has(vcx, PAGES_LABEL));
    let with = (
        bounds(vcx, "db-field-label-pages").size,
        bounds(vcx, "db-field-pages").size,
    );
    drop((host, vcx));
    // The same sheet with the tooltip taken out: nothing moves.
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &|c| {
        c.replace("tooltip = \"Pages in the print edition\"\n", "")
    });
    tall(vcx, &host);
    draw(vcx);
    assert!(!has(vcx, PAGES_LABEL));
    let without = (
        bounds(vcx, "db-field-label-pages").size,
        bounds(vcx, "db-field-pages").size,
    );
    assert_eq!(with, without, "help adds no height to the row");
}

#[gpui::test]
fn label_without_help_is_not(cx: &mut TestAppContext) {
    let (_host, vcx) = book(cx);
    assert!(has(vcx, "db-field-label-title"));
    assert!(!has(vcx, "db-field-help-title"));
}

#[gpui::test]
fn hover_shows_help(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let help = help_of(vcx, &host, "pages");
    assert_eq!(fm_ui::probe::tooltip(PAGES_LABEL), Some(help));
    assert_eq!(fm_ui::probe::tooltip("db-field-help-title"), None);
}

#[gpui::test]
fn focus_shows_tip_above_label(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    assert!(!shown(PAGES_TIP), "no tip at rest");
    click(vcx, "db-edit-pages");
    draw(vcx);
    assert!(shown(PAGES_TIP), "the tip shows while the input has focus");
    let tip = fm_ui::probe::bounds(PAGES_TIP).expect("the tip is drawn");
    let label = bounds(vcx, PAGES_LABEL);
    assert!(
        tip.bottom() <= label.top(),
        "the tip {tip:?} sits above the label {label:?}"
    );
    // The tip takes no focus: it is still in the input.
    let columns = vec!["pages".to_owned()];
    assert_eq!(
        focused_editor(vcx, &host, &columns).as_deref(),
        Some("pages")
    );
}

#[gpui::test]
fn tip_goes_on_blur(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    click(vcx, "db-edit-pages");
    draw(vcx);
    assert!(shown(PAGES_TIP));
    press(vcx, "tab");
    draw(vcx);
    assert!(!shown(PAGES_TIP), "the tip goes when focus leaves");
    drop(host);
    // And when focus goes by clicking another field.
    let (_host, vcx) = book(cx);
    click(vcx, "db-edit-pages");
    draw(vcx);
    click(vcx, "db-edit-title");
    draw(vcx);
    assert!(!shown(PAGES_TIP));
}

#[gpui::test]
fn no_second_tooltip_while_focused(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let help = help_of(vcx, &host, "pages");
    assert_eq!(fm_ui::probe::tooltip(PAGES_LABEL), Some(help.clone()));
    click(vcx, "db-edit-pages");
    draw(vcx);
    assert!(shown(PAGES_TIP));
    assert_eq!(fm_ui::probe::tooltip(PAGES_LABEL), None);
    press(vcx, "tab");
    draw(vcx);
    assert_eq!(fm_ui::probe::tooltip(PAGES_LABEL), Some(help));
}

#[gpui::test]
fn clicking_empty_space_blurs_and_shows_no_tip(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let columns = vec!["pages".to_owned()];
    click(vcx, "db-edit-pages");
    draw(vcx);
    assert!(shown(PAGES_TIP));
    // The value area's blank space, just under the input.
    let value = bounds(vcx, "db-field-value-pages");
    let input = bounds(vcx, "db-edit-pages");
    let at = gpui::point(value.right() - px(2.0), input.bottom() + px(1.0));
    vcx.simulate_click(at, Modifiers::none());
    draw(vcx);
    assert_eq!(
        focused_editor(vcx, &host, &columns),
        None,
        "a click on blank space blurs the input, as it does elsewhere"
    );
    assert!(!shown(PAGES_TIP), "and shows no tip");
    // Nor does a click on blank space show a tip from rest.
    vcx.simulate_click(at, Modifiers::none());
    draw(vcx);
    assert!(!shown(PAGES_TIP));
}

#[gpui::test]
fn create_form_has_help(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    host.model.update(vcx, |m, cx| m.new_object("book", cx));
    idle(vcx, &host);
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, PAGES_LABEL));
    assert!(!has(vcx, "db-field-help-title"));
    assert!(fm_ui::probe::tooltip(PAGES_LABEL).is_some());
    click(vcx, "db-edit-pages");
    draw(vcx);
    assert!(shown(PAGES_TIP));
    assert_eq!(fm_ui::probe::tooltip(PAGES_LABEL), None);
    press(vcx, "tab");
    draw(vcx);
    assert!(!shown(PAGES_TIP));
}

#[gpui::test]
fn read_only_field_has_help(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &|c| {
        c.replace(
            "[tables.book.fields.revision]\n",
            "[tables.book.fields.revision]\ntooltip = \"Counts the saves\"\n",
        )
    });
    tall(vcx, &host);
    draw(vcx);
    let label = "db-field-help-revision";
    assert!(field(&body(vcx, &host), "revision").read_only_tag);
    assert_eq!(
        fm_ui::probe::tooltip(label).as_deref(),
        Some("Counts the saves")
    );
    // A read-only input takes focus, so it shows the tip too.
    focus_column(vcx, &host, "revision");
    assert!(shown("db-field-help-revision-tip"));
    assert_eq!(fm_ui::probe::tooltip(label), None);
}

fn contributors(cx: &mut VisualTestContext, host: &Host) -> Section {
    host.model
        .read_with(cx, |m, _| checklist::read(m))
        .into_iter()
        .find(|s| s.relation == CONTRIB)
        .expect("the contributors section")
}

fn contrib_book(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = book(cx);
    click(vcx, leak(format!("db-m2m-{CONTRIB}-edit")));
    draw(vcx);
    (host, vcx)
}

#[gpui::test]
fn link_field_label_help(cx: &mut TestAppContext) {
    let (host, vcx) = contrib_book(cx);
    let s = contributors(vcx, &host);
    let n = s.rows.iter().position(|r| r.linked).expect("a linked row");
    let role = s.rows[n]
        .link
        .as_ref()
        .and_then(|l| l.fields.iter().find(|f| f.column == "role"))
        .expect("the role field")
        .clone();
    let help = role.help.clone().expect("the role's help");
    let label = leak(format!("db-link-{CONTRIB}-{n}-role-label"));
    let tip = leak(format!("db-link-{CONTRIB}-{n}-role-label-tip"));
    assert!(has(vcx, label));
    assert_eq!(fm_ui::probe::tooltip(label), Some(help));
    // The position field has none.
    assert!(!has(
        vcx,
        leak(format!("db-link-{CONTRIB}-{n}-position-label"))
    ));
    assert!(!shown(tip));
    // The select's own tooltip is unchanged.
    let name = format!("db-link-{CONTRIB}-{n}-role");
    assert_eq!(
        fm_ui::probe::tooltip(leak(name.clone())),
        Some(text::link_field_label(&role.display_name, &s.rows[n].label))
    );
    // Focus inside the control shows the tip above the label.
    click(vcx, leak(name));
    draw(vcx);
    press(vcx, "escape");
    draw(vcx);
    assert!(shown(tip), "the tip shows while the select has focus");
    assert_eq!(fm_ui::probe::tooltip(label), None);
    press(vcx, "tab");
    draw(vcx);
    assert!(!shown(tip));
    assert!(fm_ui::probe::tooltip(label).is_some());
}

#[gpui::test]
fn checkbox_link_field_two_line_tooltip(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_env(cx, "book", "The Quiet Harbour", &|env: &FixtureEnv| {
        env.exec("ALTER TABLE contribution ADD COLUMN lead BOOLEAN;");
        let path = env.dir().join("dbmanager.toml");
        let config = std::fs::read_to_string(&path).expect("the fixture config");
        std::fs::write(
            &path,
            config.replace(
                "[tables.contribution.fields.position]\n",
                "[tables.contribution.fields.lead]\ntype = \"bool\"\ntooltip = \"The lead author\"\n\n[tables.contribution.fields.position]\n",
            ),
        )
        .expect("the edited config");
    });
    tall(vcx, &host);
    draw(vcx);
    click(vcx, leak(format!("db-m2m-{CONTRIB}-edit")));
    draw(vcx);
    let s = contributors(vcx, &host);
    let n = s.rows.iter().position(|r| r.linked).expect("a linked row");
    let f = s.rows[n]
        .link
        .as_ref()
        .and_then(|l| l.fields.iter().find(|f| f.column == "lead"))
        .expect("the lead field");
    assert!(matches!(
        f.editor,
        super::super::link_fields::LinkEditor::Check { .. }
    ));
    let name = leak(format!("db-link-{CONTRIB}-{n}-lead"));
    assert_eq!(
        fm_ui::probe::tooltip(name),
        Some(format!(
            "{}\nThe lead author",
            text::link_field_label(&f.display_name, &s.rows[n].label)
        ))
    );
    // No separate label.
    assert!(!has(vcx, leak(format!("{name}-label"))));
    // Focus on the box shows the tip on the box, and no second tooltip.
    // (A click does not focus a checkbox: Tab on from the role select.)
    let tip = leak(format!("{name}-tip"));
    click(vcx, leak(format!("db-link-{CONTRIB}-{n}-role")));
    press(vcx, "escape");
    for _ in 0..4 {
        if shown(tip) {
            break;
        }
        press(vcx, "tab");
        draw(vcx);
    }
    assert!(shown(tip), "the tip shows on the box while it has focus");
    assert_eq!(fm_ui::probe::tooltip(name), None);
}

#[gpui::test]
fn change_tooltip_unchanged(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &|c| {
        c.replace(
            "display_name = \"Author\"\n",
            "display_name = \"Author\"\ntooltip = \"Who wrote it\"\n",
        )
    });
    tall(vcx, &host);
    draw(vcx);
    assert!(has(vcx, "db-field-help-author_id"));
    let tip = fm_ui::probe::tooltip("db-change-author_id").expect("Change has a tooltip");
    assert!(!tip.contains("Who wrote it"), "{tip}");
    assert!(tip.starts_with("Choose another"), "{tip}");
    // Focus on Change shows the field's tip.
    focus_column(vcx, &host, "author_id");
    assert!(shown("db-field-help-author_id-tip"));
    let tip = fm_ui::probe::tooltip("db-change-author_id").expect("Change has a tooltip");
    assert!(tip.starts_with("Choose another"), "{tip}");
}

/// The editors Tab reaches from the first one, in order.
fn tab_order(vcx: &mut VisualTestContext, host: &Host) -> Vec<Option<String>> {
    let columns: Vec<String> = body(vcx, host)
        .fields
        .iter()
        .filter(|f| f.editor.is_some())
        .map(|f| f.column.clone())
        .collect();
    let first = columns[0].clone();
    vcx.update(|window, cx| {
        host.view
            .update(cx, |v, cx| v.focus_field(&first, window, cx));
    });
    draw(vcx);
    let mut seen = vec![focused_editor(vcx, host, &columns)];
    for _ in 0..columns.len() + 2 {
        press(vcx, "tab");
        seen.push(focused_editor(vcx, host, &columns));
    }
    seen
}

#[gpui::test]
fn tab_order_unchanged(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    let with = tab_order(vcx, &host);
    drop((host, vcx));
    let (host, vcx) = open_labelled_with(cx, "book", "The Quiet Harbour", "", &|c| {
        c.replace("tooltip = \"Pages in the print edition\"\n", "")
    });
    tall(vcx, &host);
    draw(vcx);
    let without = tab_order(vcx, &host);
    assert_eq!(with, without);
}

#[gpui::test]
fn follow_link_saving_reason_appended(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    type_into(vcx, "db-edit-pages", "400");
    host.model.update(vcx, DbmanagerModel::save);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(host.model.read_with(vcx, |m, _| m.saving()));
    let label = host.model.read_with(vcx, |m, _| {
        super::super::values::read_body(m)
            .and_then(|b| match &field(&b, "author_id").value {
                super::super::values::Value::Reference { label, tooltip } => {
                    Some((label.clone(), tooltip.clone()))
                }
                _ => None,
            })
            .expect("a followable author")
    });
    // The tooltip is the helper's "Open <label> in <table>", then the reason.
    assert_eq!(label.1, text::open_object_label(&label.0, "Authors"));
    assert_eq!(
        fm_ui::probe::tooltip("db-follow-author_id"),
        Some(format!("{}. {}", label.1, text::REASON_SAVING))
    );
    idle(vcx, &host);
}

#[gpui::test]
fn escape_still_reverts_with_help(cx: &mut TestAppContext) {
    let (host, vcx) = book(cx);
    type_into(vcx, "db-edit-pages", "400");
    assert!(changed(vcx, &host, "pages"));
    assert!(shown(PAGES_TIP));
    press(vcx, "escape");
    draw(vcx);
    assert!(!changed(vcx, &host, "pages"));
    assert_eq!(input_text(vcx, &host, "pages"), "320");
}

#[gpui::test]
fn no_tip_in_a_failed_sheet(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    host.env
        .exec("DROP TABLE contribution; DROP TABLE loan; DROP TABLE book_genre; DROP TABLE book;");
    host.model.update(vcx, DbmanagerModel::reload);
    idle(vcx, &host);
    assert!(has(vcx, "db-sheet-failed"));
    assert!(!has(vcx, PAGES_LABEL) && !shown(PAGES_TIP));
    let (_host, vcx) = started(cx, DbmanagerFixture::Loaded);
    assert!(!has(vcx, PAGES_LABEL) && !shown(PAGES_TIP));
}

#[gpui::test]
fn no_tip_in_a_loading_sheet(cx: &mut TestAppContext) {
    let gate = cx.update(fm_ui::jobs::WorkerGate::install_closed);
    gate.open();
    let (host, vcx) = book(cx);
    // Pages has focus, so its tip is up.
    click(vcx, "db-edit-pages");
    draw(vcx);
    assert!(shown(PAGES_TIP));
    // Another book is being read: the sheet is loading.
    let other = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("book")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.iter().find(|i| i.label != "The Quiet Harbour"))
                .map(|i| i.key.clone())
        })
        .expect("another book");
    gate.close();
    host.model
        .update(vcx, |m, cx| m.open_object("book", other, cx));
    draw(vcx);
    assert!(has(vcx, "db-sheet-loading"), "the sheet is loading");
    assert!(!has(vcx, PAGES_LABEL), "no label in a loading sheet");
    assert!(!shown(PAGES_TIP), "no tip in a loading sheet");
    gate.open();
    idle(vcx, &host);
}
