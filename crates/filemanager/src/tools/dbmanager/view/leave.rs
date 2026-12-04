//! The leave dialog: "Discard unsaved changes?" while the model holds a
//! navigation back for a dirty draft. Keep editing is focused; Discard
//! changes is the danger button.

use crate::tools::dbmanager::model::LeaveRequest;
use crate::tools::dbmanager::text;
use fm_ui::widgets::{ConfirmButton, ConfirmSpec, ConfirmVariant};

/// The dialog's key (one dialog per tool and purpose).
pub const KEY: &str = "db-leave";

/// What the dialog shows for `request`.
#[must_use]
pub fn spec(request: &LeaveRequest) -> ConfirmSpec {
    ConfirmSpec::new(
        text::LEAVE_TITLE,
        text::leave_body(&request.label),
        Some(ConfirmButton {
            label: text::LEAVE_DISCARD.into(),
            variant: ConfirmVariant::Danger,
            icon: None,
        }),
    )
    .cancel_label(text::LEAVE_KEEP)
    .confirm_tooltip(text::LEAVE_DISCARD_TOOLTIP)
    .cancel_tooltip(text::LEAVE_KEEP_TOOLTIP)
}
