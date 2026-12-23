//! 0210 Countdown: the time left splits into days, hours, minutes and seconds; a past moment shows the done line.

use ely_nsh_shadcn::{CountdownVariant, countdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let now = nsh_core::time::unix_ms();
    let units = ["days", "hrs", "min", "sec"].map(|u| SharedString::from(u.to_string())).to_vec();
    view()
        .child(countdown().label("window").target(now + 90_061_500.0).units(units.clone()))
        .child(countdown().label("closed").target(now - 1000.0).done("over").variant(CountdownVariant::Inline))
}

#[test]
fn the_units_split_and_a_past_moment_is_done() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    let texts = app.screen().texts().join("|");
    assert!(texts.contains("01|DAYS") && texts.contains("01|HRS") && texts.contains("01|MIN"), "{texts}");
    assert!(app.shows("OVER"), "{texts}");
}
