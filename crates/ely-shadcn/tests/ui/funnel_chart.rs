//! 0227 FunnelChart: gives each stage's share of the first; a press picks a stage and reads its drop.

use ely_nsh_shadcn::{FunnelChartVariant, funnel_chart};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(funnel_chart().label("pipe").stages(names("boot trim done")).values(vec![80.0, 40.0, 20.0]).unit("units").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(funnel_chart().label("steps").stages(names("a")).values(vec![1.0]).variant(FunnelChartVariant::Steps))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_reads_a_stage() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("100%") && app.shows("50%") && app.shows("25%"), "{:?}", app.screen().texts());
    app.press("label:trim").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && app.shows("40.0 UNITS") && app.shows("−50.0%"), "{:?}", app.screen().texts());
}
