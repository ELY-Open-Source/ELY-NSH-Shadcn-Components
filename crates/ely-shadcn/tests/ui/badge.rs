//! 0073 Badge: screen readers hear the announcement in place of the label.

use ely_nsh_shadcn::badge;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(badge().label("12").announce("12 alerts")).child(badge().label("new"))
}

#[test]
fn announcement_replaces_the_label() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:12 alerts").unwrap());
    assert!(app.screen().matches("label:new").unwrap());
    assert!(app.shows("NEW"), "{:?}", app.screen().texts());
}
