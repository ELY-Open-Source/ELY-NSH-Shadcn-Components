//! 0075 StatusDot: screen readers hear the state word.

use ely_nsh_shadcn::{StatusDotVariant, status_dot};
use std::time::SystemTime;

use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    view().child(status_dot().label("busy").variant(StatusDotVariant::Busy))
}

#[test]
fn reads_the_state() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("label:busy").unwrap());
    assert!(app.shows("BUSY"), "{:?}", app.screen().texts());
}
