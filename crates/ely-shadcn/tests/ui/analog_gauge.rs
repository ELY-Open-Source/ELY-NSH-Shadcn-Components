//! 0324 AnalogGauge: the reading, unit and scale ends show.

use ely_nsh_shadcn::analog_gauge;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(analog_gauge().label("rail").value(24.0).min(0.0).max(50.0).labels(vec!["v dc".into(), "0 v".into(), "50 v".into()]))
}

#[test]
fn reading_and_ends_show() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("24.0") && app.shows("50 v"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:rail 24.0 v dc").unwrap());
}

#[component]
fn Broken() -> impl IntoElement {
    view().child(analog_gauge().label("rail").value(f32::NAN)).child(analog_gauge().label("low").value(-3.25))
}

#[test]
fn a_reading_that_is_no_number_is_a_dash() {
    let (app, _) = start::<Broken>();
    assert!(app.shows("–") && app.screen().matches("label:rail –").unwrap(), "{:?}", app.screen().texts());
}
