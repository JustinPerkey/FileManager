//! The tool registry: the single list of tools. Adding a tool is a module, an
//! entry in [`build`], and a [`ToolId`] variant. Tools never import each other.

pub mod dbmanager;
pub mod pipeline;
pub mod schedule;
pub mod tarpack;

use std::path::PathBuf;

use gpui::{AnyView, App, Global, SharedString, Window};

use crate::app::drop::DropTarget;

/// Which tool. The order of the variants is not the display order; [`build`]
/// is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolId {
    Pipeline,
    Tarpack,
    Schedule,
    Dbmanager,
}

impl ToolId {
    /// Every tool, in display order (the order [`build`] returns).
    pub const ALL: [ToolId; 4] = [
        ToolId::Pipeline,
        ToolId::Tarpack,
        ToolId::Schedule,
        ToolId::Dbmanager,
    ];

    /// The stable id string (the sidebar's probe tags use it).
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            ToolId::Pipeline => "pipeline",
            ToolId::Tarpack => "tarpack",
            ToolId::Schedule => "schedule",
            ToolId::Dbmanager => "dbmanager",
        }
    }
}

/// Which backend one tool runs against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Backend {
    /// The real backend (the domain crate, the real file system).
    #[default]
    Real,
    /// A fixture backend; the tool's milestone defines what each id means. Only
    /// in tests and the screenshot harness.
    #[cfg(any(test, feature = "test-support"))]
    Fixture(FixtureId),
}

/// Names one of a tool's fixture backends; each tool's milestone adds a
/// variant.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixtureId {
    Pipeline(pipeline::fixtures::PipelineFixture),
    Tarpack(tarpack::fixtures::TarpackFixture),
    Schedule(schedule::fixtures::ScheduleFixture),
    Dbmanager(dbmanager::fixtures::DbmanagerFixture),
}

/// The backend choice for every tool, installed as a global by
/// [`crate::run_with`]. A tool's `slot` reads it with [`BackendSet::get`]. Each
/// tool milestone adds its fixtures behind
/// `#[cfg(any(test, feature = "test-support"))]`.
///
/// `BackendSet::default()` is the real set and is for [`crate::run`] only;
/// tests and the harness use [`BackendSet::fixtures`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BackendSet {
    pub pipeline: Backend,
    pub tarpack: Backend,
    pub schedule: Backend,
    pub dbmanager: Backend,
}

impl Global for BackendSet {}

impl BackendSet {
    /// The set installed on `cx`; all real if none was. In test and `test-support`
    /// builds a missing set falls back to fixtures instead: a safety net so a
    /// forgotten install can never reach the real user folders.
    #[must_use]
    pub fn get(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_else(|| {
            #[cfg(any(test, feature = "test-support"))]
            {
                Self::fixtures()
            }
            #[cfg(not(any(test, feature = "test-support")))]
            {
                Self::default()
            }
        })
    }

    /// A fixture backend for every tool, each in its neutral state.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixtures() -> Self {
        Self {
            pipeline: Backend::Fixture(FixtureId::Pipeline(
                pipeline::fixtures::PipelineFixture::Empty,
            )),
            tarpack: Backend::Fixture(FixtureId::Tarpack(tarpack::fixtures::TarpackFixture::Empty)),
            schedule: Backend::Fixture(FixtureId::Schedule(
                schedule::fixtures::ScheduleFixture::Empty,
            )),
            dbmanager: Backend::Fixture(FixtureId::Dbmanager(
                dbmanager::fixtures::DbmanagerFixture::Empty,
            )),
        }
    }
}

/// What the shell asks of a tool. Every method has a default so placeholder
/// tools stay small.
pub trait ToolHooks {
    /// The tool became the current one.
    fn activated(&self, _window: &mut Window, _cx: &mut App) {}

    /// Whether the tool takes an Explorer drop now. The default is no target.
    fn drop_target(&self, _cx: &App) -> DropTarget {
        DropTarget::None
    }

    /// Files dropped on the window while this tool is current and its target
    /// is enabled. Never called with an empty list.
    fn dropped(&self, _paths: Vec<PathBuf>, _window: &mut Window, _cx: &mut App) {}

    /// One short description per piece of unsaved work. The window does not
    /// close without confirmation while any tool returns some.
    fn unsaved_work(&self, _cx: &App) -> Vec<SharedString> {
        Vec::new()
    }

    /// Screenshot harness: injects a "file changed on disk" signal into the
    /// tool's model, as its file watcher would. Does nothing by default; the
    /// tools that watch a file implement it.
    #[cfg(any(test, feature = "test-support"))]
    fn inject_file_changed(&self, _window: &mut Window, _cx: &mut App) {}
}

/// A tool as the shell holds it.
pub struct ToolSlot {
    pub id: ToolId,
    pub label: &'static str,
    /// What the tool does, in one line: the sidebar item's tooltip.
    pub summary: &'static str,
    pub view: AnyView,
    pub hooks: Box<dyn ToolHooks>,
}

/// Builds every tool, in display order.
pub fn build(window: &mut Window, cx: &mut App) -> Vec<ToolSlot> {
    vec![
        pipeline::slot(window, cx),
        tarpack::slot(window, cx),
        schedule::slot(window, cx),
        dbmanager::slot(window, cx),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn registry_order_and_labels(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| gpui::Empty);
        let slots = cx.update(build);
        let got: Vec<_> = slots.iter().map(|s| (s.id.id(), s.label)).collect();
        assert_eq!(
            got,
            [
                ("pipeline", "Pipeline"),
                ("tarpack", "Tar Packager"),
                ("schedule", "Schedule Creator"),
                ("dbmanager", "Database Manager"),
            ]
        );
        let summaries: Vec<_> = slots.iter().map(|s| s.summary).collect();
        assert_eq!(
            summaries,
            [
                pipeline::text::NAV_TOOLTIP,
                tarpack::text::NAV_TOOLTIP,
                schedule::text::NAV_TOOLTIP,
                dbmanager::text::NAV_TOOLTIP,
            ]
        );
        for s in &summaries {
            let n = s.chars().count();
            assert!(n > 0 && n <= fm_ui::text::TOOLTIP_MAX_CHARS, "{s}: {n}");
        }
        let built: Vec<_> = slots.iter().map(|s| s.id).collect();
        assert_eq!(built, ToolId::ALL, "ToolId::ALL is the display order");
        let mut ids: Vec<_> = got.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 4, "ids are unique");
    }

    fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                rs_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// "Tools never import each other": no file under `tools/<a>/` names
    /// another tool's module.
    #[test]
    fn tools_do_not_import_each_other() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tools");
        let mut tools: Vec<String> = std::fs::read_dir(&root)
            .expect("read tools")
            .map(|e| e.expect("entry").path())
            .filter(|p| p.is_dir())
            .map(|p| p.file_name().expect("name").to_string_lossy().into_owned())
            .collect();
        tools.sort();
        assert!(tools.len() >= 4, "found {tools:?}");
        let mut bad = Vec::new();
        for a in &tools {
            let mut files = Vec::new();
            rs_files(&root.join(a), &mut files);
            for file in files {
                let text = std::fs::read_to_string(&file).expect("read source");
                for (n, line) in text.lines().enumerate() {
                    if line.trim_start().starts_with("//") {
                        continue;
                    }
                    for b in tools.iter().filter(|b| *b != a) {
                        if line.contains(&format!("tools::{b}"))
                            || line.contains(&format!("super::super::{b}"))
                        {
                            bad.push(format!("{}:{}", file.display(), n + 1));
                        }
                    }
                }
                // Grouped imports: `tools::{self, tarpack::Foo}`.
                let code: String = text
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("//"))
                    .collect::<Vec<_>>()
                    .join("\n");
                for group in code.split("tools::{").skip(1) {
                    let mut depth = 1;
                    let mut body = String::new();
                    for c in group.chars() {
                        match c {
                            '{' => depth += 1,
                            '}' => depth -= 1,
                            _ => {}
                        }
                        if depth == 0 {
                            break;
                        }
                        body.push(c);
                    }
                    let mut level = 0;
                    let mut item = String::new();
                    let mut items = Vec::new();
                    for c in body.chars() {
                        match c {
                            '{' => level += 1,
                            '}' => level -= 1,
                            _ => {}
                        }
                        if c == ',' && level == 0 {
                            items.push(std::mem::take(&mut item));
                        } else {
                            item.push(c);
                        }
                    }
                    items.push(item);
                    for item in items {
                        let item = item.trim();
                        for b in tools.iter().filter(|b| *b != a) {
                            let is_b = item.strip_prefix(b.as_str()).is_some_and(|rest| {
                                !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
                            });
                            if is_b {
                                bad.push(format!("{}: grouped import of {b}", file.display()));
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "tools must not import each other: {bad:?}");
    }
}
