//! 0322 LedBar: the level reads as a percent.

use ely_nsh_shadcn::led_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(led_bar().label("bar").value(0.42).readout("{value}%"))
}

#[test]
fn level_is_read_as_percent() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("42%"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:bar 42%").unwrap());
}
