//! 0228 GaugeChart: reads the value, its unit and the scale's ends.

use ely_nsh_shadcn::{GaugeChartVariant, gauge_chart};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(gauge_chart().label("room").value(12.0).max(24.0).unit("db").marks(names("low high")))
        .child(gauge_chart().label("meter").value(30.0).max(24.0).variant(GaugeChartVariant::Meter))
}

#[test]
fn reads_value_and_ends() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("12.0") && app.shows("db") && app.shows("high") && app.shows("30.0"), "{:?}", app.screen().texts());
}
