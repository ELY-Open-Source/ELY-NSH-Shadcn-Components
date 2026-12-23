//! 0058 ScrubbableNumber: a sideways drag scrubs the number; the step arrows and keys move it by its step.

use ely_nsh_shadcn::scrubbable_number;
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(0.0_f64);
    let mut range = ely_nsh_shadcn::NumberRange::default();
    range.min = -100.0;
    view()
        .p(px(40.0))
        .child(scrubbable_number().label("tune").value(0.0).range(range).format("{value} c").on_change(move |v: &f64| value.set(*v)))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_drag_right_raises_it() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("0 c"));
    app.drag("label:tune", point(px(64.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:50"), "{:?}", app.screen().texts());
    assert!(app.shows("50 c"));
}

#[test]
fn keys_step_it() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("left").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:-1"), "{:?}", app.screen().texts());
}
