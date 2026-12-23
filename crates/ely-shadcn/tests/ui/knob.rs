//! 0301 Knob: a vertical drag and the keys turn it; a drag past a stop stays at the stop.

use ely_nsh_shadcn::knob;
use nsh_core::{platform::Os, prelude::*};

use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(0.0_f32);
    view()
        .p(px(40.0))
        .child(knob().label("gain").on_change(move |v: &f32| value.set(*v)))
        .child(text(move || format!("value:{:.2}", value.get())))
}

#[test]
fn an_upward_drag_of_half_the_travel_turns_to_the_middle() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:gain", point(px(0.0), px(-96.0)), DragOptions::default()).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:0.50"), "{:?}", app.screen().texts());
}

#[test]
fn a_drag_past_the_stop_stops_there() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:gain", point(px(0.0), px(-400.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("value:1.00"));
    app.drag("label:gain", point(px(0.0), px(48.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("value:0.75"), "{:?}", app.screen().texts());
}

#[test]
fn keys_step_while_focused() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:0.02"), "{:?}", app.screen().texts());
    app.press_key("end").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:1.00"));
}
