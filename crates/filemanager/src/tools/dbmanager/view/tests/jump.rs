//! View tests of U4: after a save bar jump link the sheet's top edge falls in
//! a gap between rows, never through a line of text. The book "The Quiet
//! Harbour" has the genre Fiction and the contributor Tomas Okafor; the
//! window is made short so the sheet scrolls and a jump can stop at the limit.

use super::*;

use super::super::save_bar::SectionKey;
use super::super::units;
use gpui::{Pixels, ScrollDelta};

const GENRES: &str = "m2m:book_genre";
const CONTRIB: &str = "m2m:contribution";

/// Rows and headings of the sheet that carry a tag.
const TAGS: [&str; 6] = [
    "db-section-fields-heading",
    "db-section-linked-title",
    "db-linked-note",
    "db-group-m2m:contribution-heading",
    "db-group-m2m:book_genre-heading",
    "db-field-title",
];

/// A book with an edit in Fields and in both relations, in a window `height`
/// px tall.
fn staged(cx: &mut TestAppContext, height: f32) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    draw(vcx);
    type_into(vcx, "db-edit-pages", "400");
    edit_links(vcx, GENRES);
    edit_links(vcx, CONTRIB);
    for (relation, label) in [(GENRES, "Poetry"), (CONTRIB, "Okafor, Tomas")] {
        let key = host
            .model
            .read_with(vcx, |m, _| {
                m.m2m(relation)
                    .and_then(|s| s.page.as_ref())
                    .and_then(|p| p.items.iter().find(|o| o.label == label))
                    .map(|o| o.key.clone())
            })
            .expect(label);
        host.model
            .update(vcx, |m, cx| m.toggle_link(relation, &key, cx));
    }
    resize(vcx, &host, 1366.0, height);
    draw(vcx);
    (host, vcx)
}

fn jump(cx: &mut VisualTestContext, host: &Host, key: &SectionKey) {
    let handle = host.view.read_with(cx, |v, _| {
        v.jump_focus.get(key).cloned().expect("a jump handle")
    });
    cx.update(|window, cx| handle.focus(window, cx));
    press(cx, "enter");
    settle(cx);
}

/// Delivers the frames a jump needs: the anchor's scroll, the clamp, the
/// settle.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.update(gpui::Window::simulate_next_frame);
        draw(cx);
    }
}

fn scroll_state(cx: &mut VisualTestContext, host: &Host) -> (Pixels, Pixels) {
    host.view.read_with(cx, |v, _| {
        (v.sheet_scroll.offset().y, v.sheet_scroll.max_offset().y)
    })
}

fn at_limit(cx: &mut VisualTestContext, host: &Host) -> bool {
    let (offset, max) = scroll_state(cx, host);
    max > px(0.0) && (-offset - max).abs() <= px(0.5)
}

/// No tagged element and no recorded unit crosses the sheet's top edge.
fn assert_gap_at_top(cx: &mut VisualTestContext, context: &str) {
    let edge = bounds(cx, "db-sheet-scroll").top();
    let eps = px(0.5);
    for name in TAGS {
        if has(cx, name) {
            let b = bounds(cx, name);
            assert!(
                b.top() >= edge - eps || b.bottom() <= edge + eps,
                "{context}: {name} {b:?} crosses the top edge {edge:?}"
            );
        }
    }
    for (top, bottom) in units::leaves() {
        assert!(
            top >= edge - eps || bottom <= edge + eps,
            "{context}: a unit {top:?}..{bottom:?} crosses the top edge {edge:?}"
        );
    }
}

fn contrib() -> SectionKey {
    SectionKey::Relation(CONTRIB.to_owned())
}

fn heading_visible(cx: &mut VisualTestContext, name: &'static str) -> bool {
    let (scroll, target) = (bounds(cx, "db-sheet-scroll"), bounds(cx, name));
    target.top() >= scroll.top() && target.bottom() <= scroll.bottom()
}

#[gpui::test]
fn jump_at_the_scroll_limit_lands_in_a_gap(cx: &mut TestAppContext) {
    let (host, vcx) = staged(cx, 640.0);
    let mut stopped = 0;
    // Window heights move the limit past every line of the last groups.
    for height in (440..=700).step_by(9) {
        resize(
            vcx,
            &host,
            1366.0,
            f32::from(u16::try_from(height).expect("small")),
        );
        draw(vcx);
        for key in [contrib(), SectionKey::Relation(GENRES.to_owned())] {
            jump(vcx, &host, &key);
            if at_limit(vcx, &host) {
                stopped += 1;
            }
            assert_gap_at_top(vcx, &format!("height {height}"));
        }
    }
    assert!(stopped > 0, "some jump was stopped by the scroll limit");
}

#[gpui::test]
fn jump_focuses_the_heading(cx: &mut TestAppContext) {
    let (host, vcx) = staged(cx, 560.0);
    jump(vcx, &host, &contrib());
    let heading = host.view.read_with(vcx, |v, _| {
        v.checklist.group(CONTRIB).expect("handles").heading.clone()
    });
    assert!(vcx.update(|window, _| heading.is_focused(window)));
    assert!(heading_visible(vcx, "db-group-m2m:contribution-heading"));
    jump(vcx, &host, &SectionKey::Fields);
    assert!(focused(vcx, &host, |v| v.fields_heading_focus.clone()));
    assert!(heading_visible(vcx, "db-section-fields-heading"));
}

fn wheel(cx: &mut VisualTestContext, dy: f32) {
    let at = bounds(cx, "db-sheet-scroll").center();
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(gpui::point(px(0.0), px(dy))),
        ..Default::default()
    });
    draw(cx);
}

#[gpui::test]
fn manual_scroll_is_not_adjusted(cx: &mut TestAppContext) {
    let (host, vcx) = staged(cx, 560.0);
    jump(vcx, &host, &contrib());
    assert!(
        !at_limit(vcx, &host),
        "the jump was stopped by the limit and snapped to a gap"
    );
    let (before, _) = scroll_state(vcx, &host);
    // A wheel step of 7 px leaves a line cut at the top; nothing moves it.
    wheel(vcx, 7.0);
    let (after, _) = scroll_state(vcx, &host);
    assert!(
        (after - before).abs() > px(0.5),
        "the wheel moved the sheet ({before:?} -> {after:?})"
    );
    settle(vcx);
    assert_eq!(scroll_state(vcx, &host).0, after, "no settle after a wheel");
    // A wheel between the jump and its settle disarms the settle: the sheet
    // rests where the clamp left it, at the limit.
    jump(vcx, &host, &SectionKey::Fields);
    let key = contrib();
    let handle = host.view.read_with(vcx, |v, _| {
        v.jump_focus.get(&key).cloned().expect("a handle")
    });
    vcx.update(|window, cx| handle.focus(window, cx));
    press(vcx, "enter");
    wheel(vcx, 3.0);
    assert!(host.view.read_with(vcx, |v, _| v.settle.is_none()));
    settle(vcx);
    assert!(at_limit(vcx, &host), "not snapped after a wheel");
}

#[gpui::test]
fn jump_not_at_the_limit_is_unchanged(cx: &mut TestAppContext) {
    // A tall window: Fields is at the top already and nothing scrolls past it.
    let (host, vcx) = staged(cx, 640.0);
    jump(vcx, &host, &contrib());
    jump(vcx, &host, &SectionKey::Fields);
    assert!(!at_limit(vcx, &host), "Fields is not at the limit");
    let scroll = bounds(vcx, "db-sheet-scroll");
    let heading = bounds(vcx, "db-section-fields-heading");
    // The section's rule sits at the sheet's top: the heading follows it by
    // the section's padding, as before.
    assert!(heading.top() >= scroll.top());
    assert!(
        heading.top() - scroll.top() < px(24.0),
        "{heading:?} {scroll:?}"
    );
    // A sheet that does not scroll is left alone.
    let (host, vcx) = staged(cx, 4000.0);
    jump(vcx, &host, &contrib());
    assert_eq!(scroll_state(vcx, &host).0, px(0.0));
}

#[gpui::test]
fn short_viewport_keeps_the_target_visible(cx: &mut TestAppContext) {
    let (host, vcx) = staged(cx, 300.0);
    for height in (260..=420).step_by(13) {
        resize(
            vcx,
            &host,
            1366.0,
            f32::from(u16::try_from(height).expect("small")),
        );
        draw(vcx);
        jump(vcx, &host, &contrib());
        assert!(
            heading_visible(vcx, "db-group-m2m:contribution-heading"),
            "height {height}"
        );
    }
}

#[test]
fn snap_delta_leaves_the_target_in_view() {
    let units = [(px(-10.0), px(14.0)), (px(20.0), px(60.0))];
    // The unit cut at the edge 0 starts there after a 10 px move.
    assert_eq!(
        units::snap_delta(&units, px(0.0), px(100.0), Some(px(50.0))),
        Some(px(10.0))
    );
    // The target would end below the viewport: no snap.
    assert_eq!(
        units::snap_delta(&units, px(0.0), px(100.0), Some(px(95.0))),
        None
    );
    // Nothing is cut: a gap.
    assert_eq!(
        units::snap_delta(&[(px(0.0), px(20.0))], px(0.0), px(100.0), None),
        None
    );
}
