//! 0228 GaugeChart: reads the value as it is given, past the end of the scale too, its unit and the scale's ends.

use ely_nsh_shadcn::{GaugeChartVariant, gauge_chart};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(gauge_chart().label("room").value(12.25).max(24.0).unit("db").marks(names("low high")))
        .child(gauge_chart().label("meter").value(30.0).max(24.0).variant(GaugeChartVariant::Meter))
        .child(gauge_chart().label("broken").value(f64::NAN))
        .child(gauge_chart().label("endless").value(3.0).max(0.0))
}

#[test]
fn reads_value_and_ends() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("12.25") && app.shows("db") && app.shows("low") && app.shows("high") && app.shows("30") && app.shows("–"), "{:?}", app.screen().texts());
    let gauge = app.screen().accessibility(Some("role:image[room]")).unwrap().expect("the dial is an image");
    assert_eq!(gauge.value.as_deref(), Some("12.25 db"));
}
