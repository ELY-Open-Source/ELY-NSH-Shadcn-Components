//! 0122 FormField: the label names the group, the marker shows, an error replaces the hint and screen readers hear it.

use ely_nsh_shadcn::form_field;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(form_field().label("serial").hint("on the plate").marker("required").required(true).child(text("control")))
        .child(form_field().label("rate").hint("clock").error("not supported").child(text("other")))
}

#[test]
fn hint_marker_and_error() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:serial").unwrap());
    assert!(app.shows("REQUIRED") && app.shows("on the plate") && app.shows("control"), "{:?}", app.screen().texts());
    assert!(app.shows("not supported") && !app.shows("clock"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:rate, not supported").unwrap());
}
