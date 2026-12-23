//! 0230 ChartTooltip: titles the card and lists each series' value, in the decimals they all need.

use ely_nsh_shadcn::{ChartTooltipVariant, chart_tooltip};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(chart_tooltip().title("ch 01").rows(names("peak rms missing")).values(vec![-3.0, -12.5]).unit("db"))
        .child(chart_tooltip().title("lines").rows(names("a")).values(vec![48250.0]).variant(ChartTooltipVariant::Line))
}

#[test]
fn lists_the_values() {
    let (app, _) = start::<Probe>();
    let texts = app.screen().texts();
    assert_eq!(texts[..7], ["ch 01", "peak", "−3.0 db", "rms", "−12.5 db", "missing", "–"], "{texts:?}");
    assert!(texts.contains(&"48,250"), "{texts:?}");
    assert!(app.screen().matches("label:ch 01").unwrap());
}
