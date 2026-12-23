//! 0215 PieChart: the legend gives each share; a legend key picks a slice and the donut's hole reads it.

use ely_nsh_shadcn::{PieChartVariant, pie_chart};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(pie_chart().label("load").slices(names("eq idle")).values(vec![1.0, 3.0]).unit("pct").total("total").variant(PieChartVariant::Donut).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(pie_chart().label("share").slices(names("a")).values(vec![2.0]))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn legend_picks_a_slice() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("25.0%") && app.shows("75.0%") && app.shows("4.0 pct") && app.shows("100.0%"), "{:?}", app.screen().texts());
    app.press("label:idle").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && app.shows("idle"), "{:?}", app.screen().texts());
}
