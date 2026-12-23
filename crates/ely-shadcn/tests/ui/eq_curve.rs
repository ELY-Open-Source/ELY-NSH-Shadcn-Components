//! 0349 EqCurve: the readout shows the chosen band; bypass reports.

use ely_nsh_shadcn::eq_curve;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            eq_curve()
                .label("eq")
                .bands(vec!["Low".into(), "Low mid".into(), "High mid".into(), "High".into()])
                .values(vec![0.15, 0.5, 0.4, 0.0, 0.65, 0.0, 0.9, -0.5])
                .labels(vec!["{band} · {freq} Hz · {gain} dB".into(), "Bypass".into(), "{band} EQ band".into()])
                .on_bypass(move |on: &bool| said.set(format!("bypass {on}"))),
        )
}

#[test]
fn readout_and_bypass() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Low · 56 Hz · +9.0 dB"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:High EQ band").unwrap());
    app.press("text:Bypass").unwrap();
    assert!(app.shows("said:bypass true"), "{:?}", app.screen().texts());
}
