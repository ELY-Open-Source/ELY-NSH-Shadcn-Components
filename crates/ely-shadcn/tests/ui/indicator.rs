//! 0084 Indicator: past the most the mark shows a plus; screen readers hear the count.

use ely_nsh_shadcn::indicator;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(indicator().label("alerts").count(120).announce("{n} unread"))
}

#[test]
fn caps_the_mark() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("99+"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:alerts 120 unread").unwrap());
}
