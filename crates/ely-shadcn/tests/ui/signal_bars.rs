//! 0328 SignalBars: lit bars are spoken; zero bars shows no lock.

use ely_nsh_shadcn::signal_bars;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(signal_bars().label("none").value(0).labels(vec!["NO LOCK".into(), "{bars} of {total} bars".into()]))
        .child(signal_bars().label("good").value(4).labels(vec!["NO LOCK".into(), "{bars} of {total} bars".into()]))
}

#[test]
fn bars_are_spoken_and_no_lock_shows() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("NO LOCK"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:none 0 of 5 bars").unwrap());
    assert!(app.screen().matches("label:good 4 of 5 bars").unwrap());
}
