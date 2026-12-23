//! 0103 Divider: a labelled rule reads as a section header.

use ely_nsh_shadcn::divider;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(divider().label("aux bus")).child(divider())
}

#[test]
fn label_is_a_header() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("aux bus"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:header[aux bus]").unwrap());
}
