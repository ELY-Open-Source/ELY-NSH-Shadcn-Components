//! 0221 Sparkline: shows the last value and the change since the first.

use ely_nsh_shadcn::{SparklineVariant, sparkline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(sparkline().label("jitter").values(vec![1.0, 4.0, 3.0]).unit("ps"))
        .child(sparkline().label("load").values(vec![5.0, 2.0]).variant(SparklineVariant::Bars))
}

#[test]
fn last_value_and_change() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("3.0 PS") && app.shows("▲2.0") && app.shows("▼3.0"), "{:?}", app.screen().texts());
}
