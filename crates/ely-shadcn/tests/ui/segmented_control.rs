//! 0033 SegmentedControl: a press chooses a segment and reports its index; segments too many to fit scroll whole; the chosen label stays readable under the pointer.

use ely_nsh_shadcn::segmented_control;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let index = signal(0_u32);
    view()
        .child(segmented_control().label("zoom").items(vec!["1x".into(), "2x".into(), "4x".into()]).on_change(move |i: &u32| index.set(*i)))
        .child(segmented_control().label("stage").items(["monitor", "playback", "record", "mixdown", "master"].map(SharedString::from).to_vec()))
        .child(text(move || format!("index:{}", index.get())))
}

#[test]
fn a_press_chooses_a_segment() {
    let (mut app, _) = start::<Probe>();
    app.press("label:4x").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("index:2"), "{:?}", app.screen().texts());
}

#[test]
fn the_chosen_label_reads_under_the_pointer() {
    let mut app = start_desktop::<Probe>();
    assert!(app.settle());
    let resting = app.screen().span_style("text:1X").unwrap().color;
    app.hover("label:1x").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().span_style("text:1X").unwrap().color, resting, "the chosen segment's label turns ink on its ink block under the pointer");
}
