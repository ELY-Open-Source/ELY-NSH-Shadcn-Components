//! 0348 FilterCurve: the readout shows cutoff and Q; the type keys report.

use ely_nsh_shadcn::filter_curve;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            filter_curve()
                .label("filter")
                .types(vec!["Low pass".into(), "High pass".into(), "Band pass".into(), "Notch".into()])
                .values(vec![0.5, 0.2])
                .labels(vec!["Cutoff".into(), "Resonance".into(), "{freq} Hz · Q {q}".into()])
                .on_type(move |i: &u32| said.set(format!("type {i}"))),
        )
}

#[test]
fn readout_and_type() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("632 Hz · Q 2.57"), "{:?}", app.screen().texts());
    app.press("text:High pass").unwrap();
    assert!(app.shows("said:type 1"), "{:?}", app.screen().texts());
}
