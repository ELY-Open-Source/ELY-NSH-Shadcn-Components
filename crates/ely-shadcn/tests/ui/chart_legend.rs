//! 0229 ChartLegend: a press hides a series, reports it and tells screen readers; another shows it again.

use ely_nsh_shadcn::{ChartLegendEvent, ChartLegendVariant, chart_legend};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(chart_legend().label("keys").items(names("mic line")).hidden("hidden").on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, shown) = e; said.set(format!("{i} {shown}")) }))
        .child(chart_legend().label("stack").items(names("a")).variant(ChartLegendVariant::Column))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_hides_and_shows() {
    let (mut app, _) = start::<Probe>();
    app.press("label:line").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:1 false"), "{:?}", app.screen().texts());
    app.press("label:line, hidden").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:1 true"), "{:?}", app.screen().texts());
}
