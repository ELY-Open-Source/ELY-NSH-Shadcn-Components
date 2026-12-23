//! 0305 Fader: a drag of the cap and the keys move it, snapping to its step.

use ely_nsh_shadcn::fader;
use nsh_core::{platform::Os, prelude::*};

use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(0.0_f32);
    view()
        .p(px(40.0))
        .child(fader().label("level").value(-48.0).min(-48.0).max(6.0).step(6.0).on_change(move |v: &f32| value.set(*v)))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_drag_to_the_top_reaches_the_max() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:level", point(px(0.0), px(-400.0)), DragOptions::default()).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:6"), "{:?}", app.screen().texts());
}

#[test]
fn a_short_drag_snaps_to_the_step() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:level", point(px(0.0), px(-20.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("value:-42"), "{:?}", app.screen().texts());
}

#[test]
fn keys_step_and_jump() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:-42"), "{:?}", app.screen().texts());
    app.press_key("home").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:-48"));
}
