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
    let resting = app.screen().span_style("text:1x").unwrap().color;
    app.hover("label:1x").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().span_style("text:1x").unwrap().color, resting, "the chosen segment's label turns ink on its ink block under the pointer");
}

#[component]
fn Roomy() -> impl IntoElement {
    let wide = signal(false);
    view()
        .child(text("widen").on_press(move |_: &PressEvent| wide.set(true)).focusable(false))
        .child(view().w(move || if wide.get() { px(380.0) } else { px(150.0) }).child(segmented_control().label("stage").items(["a", "playback", "record"].map(SharedString::from).to_vec())))
        .child(segmented_control().label("copy").items(["a1", "playback1", "record1"].map(SharedString::from).to_vec()))
}

#[test]
fn segments_stand_apart_again_once_there_is_room() {
    let mut app = start_desktop::<Roomy>();
    let wide = |app: &nsh_testing::Headless, label: &str| {
        let id = app.screen().press_target(&format!("label:{label}")).unwrap().unwrap();
        app.screen().layout_nodes().iter().find(|n| n.id == id).unwrap().bounds.size.width.0
    };
    assert!(wide(&app, "playback1") - ely_nsh_shadcn::tokens::space::S3.0 * 2.0 >= 50.0, "a control with room is drawn close: {}", wide(&app, "playback1"));
    let close = wide(&app, "playback");
    app.press("text:widen").unwrap();
    assert!(app.settle());
    assert!(wide(&app, "playback") >= close + 15.0, "still close: {close} then {}", wide(&app, "playback"));
}
