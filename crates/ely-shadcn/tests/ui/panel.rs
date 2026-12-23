//! 0108 Panel: the header shows the title and meta over the body; screen readers hear a group named by the title.

use std::time::SystemTime;

use ely_nsh_shadcn::panel;
use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    view().child(panel().title("signal matrix").meta("8x8").child(text("routes")))
}

#[test]
fn shows_header_and_body() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.shows("SIGNAL MATRIX") && app.shows("8x8") && app.shows("routes"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:signal matrix").unwrap());
}
