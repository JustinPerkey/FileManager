//! View tests of U2: the notices' and the open failure's paths inside their
//! banners, the header's backup line, the config problems' tone icon and the
//! config line's tags.

use super::*;

use super::super::config_problems::summary_tone;
use super::keys::wait_for_opens;
use fm_ui::widgets::IconName;

fn toggle_dev(cx: &mut VisualTestContext) {
    cx.update(|_, cx| crate::app::dev_mode::DevMode::toggle(cx));
    cx.run_until_parked();
    draw(cx);
}

fn inside(outer: gpui::Bounds<Pixels>, inner: gpui::Bounds<Pixels>) -> bool {
    inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
        && inner.left() >= outer.left()
        && inner.right() <= outer.right()
}

fn first_save(cx: &mut TestAppContext) -> (Host, &mut VisualTestContext) {
    let (host, vcx) = open_labelled(cx, "book", "The Quiet Harbour", "");
    tall(vcx, &host);
    type_into(vcx, "db-edit-pages", "400");
    click(vcx, "db-save");
    idle(vcx, &host);
    (host, vcx)
}

#[gpui::test]
fn backup_notice_path_is_inside_the_banner(cx: &mut TestAppContext) {
    let (host, vcx) = first_save(cx);
    assert!(has(vcx, "db-notice"));
    let (sentence, path) = host.model.read_with(vcx, |m, _| {
        let n = m.notice().expect("notice");
        (n.sentence(), n.path().map(str::to_owned))
    });
    assert_eq!(sentence, text::BACKUP_SAVED);
    assert!(path.is_some(), "the backup's path");
    assert!(has(vcx, "banner-path"));
    assert!(inside(bounds(vcx, "db-notice"), bounds(vcx, "banner-path")));
}

#[gpui::test]
fn starter_notice_path_and_config_line_after_edit_config(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    toggle_dev(vcx);
    assert!(has(vcx, "db-config-missing") && !has(vcx, "db-config-path"));
    click(vcx, "db-edit-config");
    wait_for_opens(vcx, &host, 1);
    idle(vcx, &host);
    assert!(has(vcx, "db-notice"));
    let (sentence, path) = host.model.read_with(vcx, |m, _| {
        let n = m.notice().expect("notice");
        (n.sentence(), n.path().map(str::to_owned))
    });
    assert_eq!(sentence, text::STARTER_CREATED);
    let display = snapshot(vcx, &host).config.display.expect("config display");
    assert_eq!(path.as_deref(), Some(display.as_str()));
    assert!(inside(bounds(vcx, "db-notice"), bounds(vcx, "banner-path")));
    assert!(
        has(vcx, "db-config-path"),
        "the config was reloaded at once"
    );
    assert!(!has(vcx, "db-config-missing"));
}

#[gpui::test]
fn notice_without_path_draws_none(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    toggle_dev(vcx);
    click(vcx, "db-edit-config");
    wait_for_opens(vcx, &host, 1);
    idle(vcx, &host);
    host.model.update(vcx, DbmanagerModel::dismiss_notice);
    host.model.update(vcx, DbmanagerModel::inject_file_changed);
    idle(vcx, &host);
    assert!(has(vcx, "db-notice"));
    assert!(host
        .model
        .read_with(vcx, |m, _| m.notice().is_some_and(|n| n.path().is_none())));
    assert!(!has(vcx, "banner-path"));
}

#[gpui::test]
fn open_failure_path_is_inside_the_banner(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::StateWarning);
    assert!(has(vcx, "db-open-failed"));
    let display = snapshot(vcx, &host)
        .database
        .expect("the failed slot")
        .display;
    assert_ne!(display, "");
    assert!(has(vcx, "banner-path"));
    let banner = bounds(vcx, "db-open-failed");
    assert!(inside(banner, bounds(vcx, "banner-path")));
    // The wrapper holds the banner and nothing else: below the banner's last
    // content (its path, or the Details toggle) only its padding and border
    // remain, less than the old path line below it (a line and a gap).
    let mut last = bounds(vcx, "banner-path").bottom();
    if has(vcx, "banner-details-toggle") {
        last = last.max(bounds(vcx, "banner-details-toggle").bottom());
    }
    let below = banner.bottom() - last;
    assert!(
        below < gpui::px(12.0),
        "{below:?} under the banner's content"
    );
}

#[gpui::test]
fn backup_line_label_and_mono_name(cx: &mut TestAppContext) {
    let (host, vcx) = first_save(cx);
    draw(vcx);
    assert!(has(vcx, "db-backup-line"));
    let backup = snapshot(vcx, &host).backup_path.expect("backup path");
    let name = backup
        .file_name()
        .expect("file name")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        fm_ui::probe::text("db-backup-label").as_deref(),
        Some(text::BACKUP_LABEL)
    );
    assert_eq!(
        fm_ui::probe::text("db-backup-name").as_deref(),
        Some(name.as_str())
    );
    assert_eq!(
        fm_ui::probe::tooltip("db-backup-line").as_deref(),
        Some(backup.display().to_string().as_str()),
        "the tooltip is the full path"
    );
    let line = bounds(vcx, "db-backup-line");
    let label = fm_ui::probe::bounds("db-backup-label").expect("label");
    let file = fm_ui::probe::bounds("db-backup-name").expect("name");
    assert!(inside(line, label) && inside(line, file));
    assert!(label.right() <= file.left(), "the name follows the label");
}

#[gpui::test]
fn config_problems_tone_icon_by_severity(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::Diagnostics);
    let s = snapshot(vcx, &host);
    assert!(s.error_count > 0);
    assert!(has(vcx, "db-config-problems-tone"));
    assert!(
        bounds(vcx, "db-config-problems-tone").right()
            <= bounds(vcx, "db-config-problems-toggle").left()
    );
    // The toggle is the panel's only control.
    let in_panel: Vec<_> = fm_ui::probe::controls()
        .into_iter()
        .filter(|c| c.id.starts_with("db-config-problems"))
        .collect();
    assert_eq!(in_panel.len(), 1, "{in_panel:?}");
    assert_eq!(summary_tone(1, 'd', 'w'), (IconName::XCircle, 'd'));
    assert_eq!(summary_tone(0, 'd', 'w'), (IconName::AlertTriangle, 'w'));
}

#[gpui::test]
fn config_line_tags_by_state(cx: &mut TestAppContext) {
    let (host, vcx) = started(cx, DbmanagerFixture::ConfigMissing);
    assert_eq!(snapshot(vcx, &host).config.status, ConfigStatus::Missing);
    assert!(has(vcx, "db-config-line"));
    assert!(has(vcx, "db-config-missing") && !has(vcx, "db-config-path"));
    let (host, vcx) = started(cx, DbmanagerFixture::Loaded);
    assert_ne!(snapshot(vcx, &host).config.status, ConfigStatus::Missing);
    assert!(has(vcx, "db-config-line"));
    assert!(has(vcx, "db-config-path") && !has(vcx, "db-config-missing"));
}

#[gpui::test]
fn deleted_notice_with_backup_shows_sentence_and_path(cx: &mut TestAppContext) {
    let (host, vcx) = open_labelled(cx, "member", "Jonas Weber", "");
    click(vcx, "db-delete");
    idle(vcx, &host);
    click(vcx, "dialog-confirm");
    idle(vcx, &host);
    draw(vcx);
    let notice = host.model.read_with(vcx, |m, _| m.notice().cloned());
    let Some(crate::tools::dbmanager::model::Notice::Deleted {
        backup: Some(path), ..
    }) = notice.clone()
    else {
        panic!("a delete with the session's backup: {notice:?}");
    };
    let notice = notice.expect("notice");
    assert!(notice.sentence().ends_with(text::BACKUP_SAVED));
    assert_eq!(notice.path(), Some(path.as_str()));
    assert!(has(vcx, "banner-path"));
    assert!(inside(bounds(vcx, "db-notice"), bounds(vcx, "banner-path")));
}
