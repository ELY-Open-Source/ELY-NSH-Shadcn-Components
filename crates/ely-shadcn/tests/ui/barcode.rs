//! 0095 Barcode: the value shows under the bars; screen readers hear the label.

use ely_nsh_shadcn::barcode;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(barcode().value("ELY01-0491").label("serial"))
}

#[test]
fn shows_the_value() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ELY01-0491"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:serial").unwrap());
}
