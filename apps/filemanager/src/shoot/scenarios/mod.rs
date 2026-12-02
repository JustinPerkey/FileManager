//! The scenario list. This directory belongs to the ui-implementer, who adds
//! one scenario per manual screenshot.
//! Order here is the order the harness runs and lists them.

mod pipeline;

use super::Scenario;

/// Every scenario, in order.
#[must_use]
pub fn all() -> Vec<Scenario> {
    pipeline::all()
}
