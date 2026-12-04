//! Tar Packager: the model (manifest and build sides), its backend, its copy
//! and (for tests and the harness) its fixtures. The view is the
//! ui-implementer's; `view/` holds a plain stand-in until it replaces it.

pub mod backend;
#[cfg(any(test, feature = "test-support"))]
pub mod fixtures;
pub mod model;
pub mod text;
pub mod view;

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use gpui::{App, AppContext as _, Entity, Window};

pub use self::model::TarpackModel;
use crate::app::drop::DropTarget;
use crate::tools::{Backend, BackendSet, ToolHooks, ToolId, ToolSlot};

use self::backend::{RealTarpack, TarpackBackend};

struct Hooks {
    model: Entity<TarpackModel>,
}

impl ToolHooks for Hooks {
    fn activated(&self, _window: &mut Window, cx: &mut App) {
        self.model.update(cx, TarpackModel::activated);
    }

    fn drop_target(&self, cx: &App) -> DropTarget {
        match self.model.read(cx).drop_availability() {
            Ok(()) => DropTarget::Enabled {
                label: text::DROP_LABEL.into(),
            },
            Err(reason) => DropTarget::Disabled {
                reason: reason.into(),
            },
        }
    }

    fn dropped(&self, paths: Vec<PathBuf>, _window: &mut Window, cx: &mut App) {
        self.model.update(cx, |m, cx| m.dropped(paths, cx));
    }

    #[cfg(any(test, feature = "test-support"))]
    fn inject_file_changed(&self, _window: &mut Window, cx: &mut App) {
        self.model.update(cx, TarpackModel::file_changed);
    }
}

fn backend_for(cx: &App) -> Box<dyn TarpackBackend> {
    match BackendSet::get(cx).tarpack {
        Backend::Real => Box::new(RealTarpack::new()),
        #[cfg(any(test, feature = "test-support"))]
        Backend::Fixture(crate::tools::FixtureId::Tarpack(fixture)) => {
            Box::new(fixtures::FixtureTarpack::from_fixture(fixture))
        }
        #[cfg(any(test, feature = "test-support"))]
        Backend::Fixture(other) => panic!("not a Tar Packager fixture: {other:?}"),
    }
}

pub(super) fn slot(window: &mut Window, cx: &mut App) -> ToolSlot {
    let backend = backend_for(cx);
    let model = cx.new(|cx| TarpackModel::new(backend, cx));
    ToolSlot {
        id: ToolId::Tarpack,
        label: "Tar Packager",
        summary: text::NAV_TOOLTIP,
        view: cx
            .new(|cx| view::TarpackView::new(model.clone(), window, cx))
            .into(),
        hooks: Box::new(Hooks { model }),
    }
}
