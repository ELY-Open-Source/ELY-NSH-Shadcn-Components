//! 0321 PeakMeter: the peak holds until the reset key clears it.

use ely_nsh_shadcn::peak_meter;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            peak_meter()
                .label("peak")
                .channels(vec!["L".into(), "R".into()])
                .values(vec![-12.0, 0.0])
                .labels(vec!["HOLD".into(), "CLIP".into(), "reset".into(), "{value} db".into()])
                .on_reset(move || said.set("reset".into())),
        )
}

#[test]
fn holds_peak_until_reset() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("0.0 db"), "{:?}", app.screen().texts());
    app.press("label:reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:reset"), "{:?}", app.screen().texts());
    assert!(app.shows("−60.0 db"), "{:?}", app.screen().texts());
}
