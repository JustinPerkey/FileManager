//! Plain values start where an input's text starts.

use super::*;

/// The sheet's cell edge, and the left of the wrapper of `column`'s plain
/// value: the wrapper starts at the edge and insets its text by
/// `PLAIN_INSET`, which is where an input's text starts (the input's own left
/// is the cell edge too).
fn edge_and_wrapper(
    cx: &mut VisualTestContext,
    column: &'static str,
    wrapper: &'static str,
) -> (gpui::Pixels, gpui::Pixels) {
    let _ = column;
    (
        bounds(cx, "db-edit-title").left(),
        bounds(cx, wrapper).left(),
    )
}

#[gpui::test]
fn plain_values_start_at_input_text(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "book");
    tall(vcx, &host);
    draw(vcx);
    for name in ["db-value-author_id", "db-value-id"] {
        let (edge, wrapper) = edge_and_wrapper(vcx, "title", name);
        assert!(
            (edge - wrapper).abs() <= px(0.5),
            "{name} wrapper {wrapper:?} vs input {edge:?}"
        );
    }
}

#[gpui::test]
fn staged_reference_does_not_jump(cx: &mut TestAppContext) {
    let (host, vcx) = new_form(cx, "book");
    tall(vcx, &host);
    draw(vcx);
    let before = bounds(vcx, "db-value-author_id").left();
    click(vcx, "db-change-author_id");
    idle(vcx, &host);
    draw(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    idle(vcx, &host);
    draw(vcx);
    let after = bounds(vcx, "db-value-author_id").left();
    assert!(
        (before - after).abs() <= px(0.5),
        "{before:?} then {after:?}"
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
    let (edge, wrapper) = edge_and_wrapper(vcx, "title", "db-value-author_id");
    assert!((edge - wrapper).abs() <= px(0.5), "{wrapper:?} vs {edge:?}");
}
