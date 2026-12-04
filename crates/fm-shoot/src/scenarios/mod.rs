//! The scenario list. This directory belongs to the ui-implementer, who adds
//! one scenario per manual screenshot.
//! Order here is the order the harness runs and lists them.

mod dbmanager;
mod pipeline;
mod schedule;
mod tarpack;

use super::Scenario;

/// Every scenario, in order.
#[must_use]
pub fn all() -> Vec<Scenario> {
    let mut all = pipeline::all();
    all.extend(dbmanager::all());
    all.extend(schedule::all());
    all.extend(tarpack::all());
    all
}
