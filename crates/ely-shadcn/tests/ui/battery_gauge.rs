//! 0327 BatteryGauge: low charge and charging are spoken with the readout.

use ely_nsh_shadcn::battery_gauge;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(battery_gauge().label("low").value(0.1).labels(vec!["CHARGING".into(), "LOW BATT".into(), "{value}%".into()]))
        .child(battery_gauge().label("full").value(0.5).charging(true).labels(vec!["CHARGING".into(), "LOW BATT".into(), "{value}%".into()]))
}

#[test]
fn low_and_charging_are_spoken() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:low 10% LOW BATT").unwrap());
    assert!(app.screen().matches("label:full 50% CHARGING").unwrap());
}
