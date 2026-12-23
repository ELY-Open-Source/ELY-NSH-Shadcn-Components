//! 0230 ChartTooltip: titles the card and lists each series' value.

use ely_nsh_shadcn::{ChartTooltipVariant, chart_tooltip};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(chart_tooltip().title("ch 01").rows(names("peak rms")).values(vec![-3.0, -12.5]).unit("db"))
        .child(chart_tooltip().title("dark").rows(names("a")).values(vec![1.0]).variant(ChartTooltipVariant::Inverse))
}

#[test]
fn lists_the_values() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("CH 01") && app.shows("PEAK") && app.shows("-12.5 DB") && app.shows("DARK"), "{:?}", app.screen().texts());
}
