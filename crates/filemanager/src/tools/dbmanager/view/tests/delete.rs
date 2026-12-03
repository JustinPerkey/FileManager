//! View tests of delete: the header button, the Delete key, and the dialog
//! for each state the model drives. A child of `view/tests.rs`.

use super::*;

use crate::tools::dbmanager::draft::EditorInput;
use crate::tools::dbmanager::model::{DeleteDialogNotice, DeleteState, Notice};

/// Draws a few frames; a focus hint steered after a draw lands in the next.
fn settle(cx: &mut VisualTestContext, host: &Host) {
    idle(cx, host);
    // The tests have no frame loop: deliver the next frame by hand.
    for _ in 0..3 {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }
}

fn delete_state(cx: &mut VisualTestContext, host: &Host) -> Option<DeleteState> {
    host.model.read_with(cx, |m, _| m.delete_state().cloned())
}

fn jonas(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    open_labelled(cx, "member", "Jonas Weber", "")
}

#[gpui::test]
fn delete_button_only_when_allowed(cx: &mut TestAppContext) {
    let (host, vcx) = jonas(cx);
    assert!(has(vcx, "db-delete"), "member allows deleting");
    drop((host, vcx));

    // A pickable table never allows it.
    let (_host, vcx) = open_labelled(cx, "publisher", "Northwind Press", "");
    assert!(has(vcx, "db-sheet-title"));
    assert!(!has(vcx, "db-delete"));

    // Nor does a table the config leaves without allow_delete.
    let (host, vcx) = open_labelled_with(cx, "member", "Jonas Weber", "", &|c| {
        c.replace("allow_delete = true", "allow_delete = false")
    });
    assert!(has(vcx, "db-sheet-title"));
    assert!(!has(vcx, "db-delete"));
    assert!(!host.model.read_with(vcx, |m, _| m.can_delete("member")));
}

#[gpui::test]
fn delete_previews_then_dialog_starts_on_cancel(cx: &mut TestAppContext) {
    let (host, vcx) = jonas(cx);
    // Checking: no dialog yet, and the button is busy.
    host.model.update(vcx, DbmanagerModel::request_delete);
    vcx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(matches!(
        delete_state(vcx, &host),
        Some(DeleteState::Checking { .. })
    ));
    assert!(has(vcx, "db-delete"));
    assert!(!has(vcx, "dialog-confirm"));
    idle(vcx, &host);
    assert!(matches!(
        delete_state(vcx, &host),
        Some(DeleteState::Confirm(_))
    ));
    assert!(has(vcx, "dialog-confirm") && has(vcx, "dialog-cancel"));
    assert!(has(vcx, "db-delete-groups"), "Jonas has loans");
    // Focus is on Cancel: Enter cancels and nothing is deleted.
    press(vcx, "enter");
    idle(vcx, &host);
    assert!(delete_state(vcx, &host).is_none());
    assert!(!has(vcx, "dialog-confirm"));
    // Escape cancels too.
    click(vcx, "db-delete");
    idle(vcx, &host);
    assert!(has(vcx, "dialog-confirm"));
    press(vcx, "escape");
    idle(vcx, &host);
    assert!(delete_state(vcx, &host).is_none());
    assert!(!has(vcx, "dialog-confirm"));
}

#[gpui::test]
fn blocked_dialog_offers_only_close(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::DeleteBlocked);
    resize(vcx, &host, 1366.0, 800.0);
    host.model
        .update(vcx, |m, cx| m.choose_table("publisher", cx));
    idle(vcx, &host);
    let key = host
        .model
        .read_with(vcx, |m, _| {
            m.list_state("publisher")
                .and_then(|l| l.page.as_ref())
                .and_then(|p| p.items.first())
                .map(|i| i.key.clone())
        })
        .expect("a publisher");
    host.model
        .update(vcx, |m, cx| m.open_object("publisher", key, cx));
    idle(vcx, &host);
    click(vcx, "db-delete");
    idle(vcx, &host);
    assert!(matches!(
        delete_state(vcx, &host),
        Some(DeleteState::Blocked(_))
    ));
    assert!(has(vcx, "dialog-cancel"));
    assert!(!has(vcx, "dialog-confirm"), "only Close");
    assert!(has(vcx, "db-delete-blocking"));
    click(vcx, "dialog-cancel");
    idle(vcx, &host);
    assert!(delete_state(vcx, &host).is_none());
    assert!(!has(vcx, "dialog-cancel"));
}

#[gpui::test]
fn impact_changed_notice_in_dialog(cx: &mut TestAppContext) {
    let (host, vcx) = jonas(cx);
    click(vcx, "db-delete");
    idle(vcx, &host);
    assert!(!has(vcx, "db-delete-notice"));
    host.env.exec("DELETE FROM loan WHERE member_id = 2");
    click(vcx, "dialog-confirm");
    settle(vcx, &host);
    let Some(DeleteState::Confirm(dialog)) = delete_state(vcx, &host) else {
        panic!("the confirmation again");
    };
    assert_eq!(dialog.notice, Some(DeleteDialogNotice::ImpactChanged));
    assert!(has(vcx, "db-delete-notice"));
    assert!(has(vcx, "dialog-confirm"));
}

#[gpui::test]
fn config_changed_notice_in_dialog(cx: &mut TestAppContext) {
    let (host, vcx) = jonas(cx);
    click(vcx, "db-delete");
    idle(vcx, &host);
    let path = host.env.dir().join("dbmanager.toml");
    let mut config = std::fs::read_to_string(&path).expect("config");
    config.push_str("\n# touched\n");
    std::fs::write(&path, config).expect("config");
    click(vcx, "dialog-confirm");
    settle(vcx, &host);
    let Some(DeleteState::Confirm(dialog)) = delete_state(vcx, &host) else {
        panic!("the confirmation again");
    };
    assert_eq!(dialog.notice, Some(DeleteDialogNotice::ConfigReloaded));
    assert!(has(vcx, "db-delete-notice"));
}

#[gpui::test]
fn delete_key_on_list_item_opens_dialog(cx: &mut TestAppContext) {
    let (host, vcx) = with_members(cx, 0);
    focus_handle(vcx, &host, list_focus);
    press(vcx, "down");
    press(vcx, "delete");
    idle(vcx, &host);
    let Some(DeleteState::Confirm(dialog)) = delete_state(vcx, &host) else {
        panic!("the confirmation for the row under the cursor");
    };
    let second = host.model.read_with(vcx, |m, _| {
        m.list_state("member")
            .and_then(|l| l.page.as_ref())
            .map(|p| p.items[1].label.clone())
    });
    assert_eq!(Some(dialog.label), second);
    assert!(has(vcx, "dialog-confirm"));
    press(vcx, "escape");
    idle(vcx, &host);

    // Where the table does not allow it, the key does nothing.
    let (host, vcx) = open_labelled_with(cx, "member", "Jonas Weber", "", &|c| {
        c.replace("allow_delete = true", "allow_delete = false")
    });
    focus_handle(vcx, &host, list_focus);
    press(vcx, "delete");
    idle(vcx, &host);
    assert!(delete_state(vcx, &host).is_none());
}

#[gpui::test]
fn success_notice_and_focus_list(cx: &mut TestAppContext) {
    let (host, vcx) = jonas(cx);
    click(vcx, "db-delete");
    idle(vcx, &host);
    click(vcx, "dialog-confirm");
    settle(vcx, &host);
    assert!(delete_state(vcx, &host).is_none());
    assert!(!has(vcx, "dialog-confirm"));
    let notice = host.model.read_with(vcx, |m, _| m.notice().cloned());
    assert!(matches!(notice, Some(Notice::Deleted { .. })));
    assert!(has(vcx, "db-notice"));
    assert_eq!(
        host.model.read_with(vcx, |m, _| m.place().clone()),
        Place::Table {
            table: "member".into()
        }
    );
    assert!(focused(vcx, &host, list_heading));
}

#[gpui::test]
fn dirty_draft_line_in_dialog(cx: &mut TestAppContext) {
    let (host, vcx) = jonas(cx);
    click(vcx, "db-delete");
    idle(vcx, &host);
    assert!(!has(vcx, "db-delete-draft"), "a clean draft");
    press(vcx, "escape");
    idle(vcx, &host);
    host.model.update(vcx, |m, cx| {
        m.edit("name", EditorInput::Text("Jonas W.".into()), cx);
    });
    click(vcx, "db-delete");
    idle(vcx, &host);
    let Some(DeleteState::Confirm(dialog)) = delete_state(vcx, &host) else {
        panic!("the confirmation");
    };
    assert!(dialog.discards_draft);
    assert!(has(vcx, "db-delete-draft"));
}
