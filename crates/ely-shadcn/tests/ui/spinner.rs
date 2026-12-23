//! 0076 Spinner: screen readers hear a progress bar named by the label.

use ely_nsh_shadcn::spinner;
use std::time::SystemTime;

use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    view().child(spinner().label("syncing"))
}

#[test]
fn reads_as_progress() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("role:progressbar[syncing]").unwrap());
}
