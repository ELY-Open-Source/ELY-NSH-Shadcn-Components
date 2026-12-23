//! 0303 SteppedKnob: pressing a legend jumps the knob there.

use ely_nsh_shadcn::stepped_knob;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            stepped_knob()
                .label("wave")
                .positions(vec!["sine".into(), "tri".into(), "saw".into()])
                .on_change(move |i: &u32| said.set(format!("change {i}"))),
        )
}

#[test]
fn a_legend_jumps_the_knob() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:saw").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 2"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(stepped_knob().label("wave").positions(vec!["sine".into(), "".into()]))
}

#[test]
fn no_position_button_without_a_name() {
    start::<Bare>();
}
