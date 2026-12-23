//! 0347 LfoShape: the readout shows the rate; the shape and sync keys report.

use ely_nsh_shadcn::lfo_shape;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            lfo_shape()
                .label("lfo")
                .shapes(vec!["SINE".into(), "TRI".into(), "SAW".into(), "SQUARE".into(), "S&H".into()])
                .values(vec![1.0, 0.5])
                .labels(vec!["RATE".into(), "DEPTH".into(), "SYNC".into(), "{value} HZ".into()])
                .on_shape(move |i: &u32| said.set(format!("shape {i}")))
                .on_sync(move |on: &bool| said.set(format!("sync {on}"))),
        )
}

#[test]
fn shape_and_sync_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("1.00 HZ"), "{:?}", app.screen().texts());
    app.press("text:SAW").unwrap();
    assert!(app.shows("said:shape 2"), "{:?}", app.screen().texts());
    app.press("text:SYNC").unwrap();
    assert!(app.shows("said:sync true"), "{:?}", app.screen().texts());
}
