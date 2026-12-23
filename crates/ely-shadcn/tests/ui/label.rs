//! 0061 Label: the unit and the required tag show and join the label screen readers hear.

use ely_nsh_shadcn::label;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(label().text("gain").note("db").required("required"))
}

#[test]
fn the_tag_joins_the_label() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("GAIN") && app.shows("DB") && app.shows("REQUIRED"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:gain db required").unwrap());
}
