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
                .bands(vec!["LOW".into(), "LO-MID".into(), "HI-MID".into(), "HIGH".into()])
                .values(vec![0.15, 0.5, 0.4, 0.0, 0.65, 0.0, 0.9, -0.5])
                .labels(vec!["{band} {freq} HZ {gain} DB".into(), "BYPASS".into(), "{band} EQ band".into()])
                .on_bypass(move |on: &bool| said.set(format!("bypass {on}"))),
        )
}

#[test]
fn readout_and_bypass() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("LOW 56 HZ +9.0 DB"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:HIGH EQ band").unwrap());
    app.press("text:BYPASS").unwrap();
    assert!(app.shows("said:bypass true"), "{:?}", app.screen().texts());
}
