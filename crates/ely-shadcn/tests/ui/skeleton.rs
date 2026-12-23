//! 0079 Skeleton: screen readers hear the label, busy, while it stands in.

use ely_nsh_shadcn::skeleton;
use std::time::SystemTime;

use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    view().child(skeleton().label("loading panel").lines(4))
}

#[test]
fn reads_the_label() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("label:loading panel").unwrap());
    assert!(app.screen().accessibility_state("label:loading panel").unwrap().busy);
}
