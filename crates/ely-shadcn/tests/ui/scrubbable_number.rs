//! 0058 ScrubbableNumber: a sideways drag scrubs the number, the readout following before it is let go; keys move it by its step.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{NumberRange, scrubbable_number, tokens::size};
use nsh_core::{platform::Os, prelude::*, time::Clock};
use nsh_testing::DragOptions;

use crate::{start, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(0.0_f64);
    let range = NumberRange::new(-100.0, 100.0, 1.0);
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

#[test]
fn the_readout_follows_a_drag_still_held() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.drag_and_hold("label:tune", point(px(64.0), px(0.0)), DragOptions::default()).unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("50 c") && app.shows("value:0"), "{:?}", app.screen().texts());
    app.drop_held().unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:50"), "{:?}", app.screen().texts());
}

#[component]
fn Fractions() -> impl IntoElement {
    let value = signal(0.0_f64);
    view()
        .p(px(40.0))
        .child(scrubbable_number().label("cap").value(5.0).range(NumberRange::new(0.0, 9.75, 1.0)).format("{value} v").on_change(move |v: &f64| value.set(*v)))
        .child(scrubbable_number().label("rate").value(20.3).range(NumberRange::new(0.0, 100.0, 0.1)).format("{value} hz"))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn fractions_read_as_they_are() {
    let (mut app, _) = start::<Fractions>();
    assert!(app.shows("20.3 hz"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("end").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:9.75") && app.shows("9.75 v"), "{:?}", app.screen().texts());
}

#[component]
fn Unsnapped() -> impl IntoElement {
    let value = signal(0.0_f64);
    let took = move |v: &f64| value.set(*v);
    view()
        .p(px(40.0))
        .child(scrubbable_number().label("lanes").range(NumberRange::new(10.0, 20.0, 1.0)).format("{value} l").on_change(took))
        .child(scrubbable_number().label("mix").value(0.35).range(NumberRange::new(0.0, 1.0, 0.1)).format("{value} m").on_change(took))
        .child(text(move || format!("value:{:.2}", value.get())))
}

#[test]
fn the_plus_button_steps_from_the_number_shown() {
    let (mut app, _) = start::<Unsnapped>();
    assert!(app.shows("10 l"), "{:?}", app.screen().texts());
    let side = nsh_core::Size::new(size::CONTROL_SMALL, size::CONTROL_SMALL);
    let buttons: Vec<_> = app.screen().layout_nodes().into_iter().filter(|n| n.bounds.size == side).map(|n| n.id).collect();
    app.press(&format!("view:{}", buttons[1])).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:11.00") && app.shows("11 l"), "{:?}", app.screen().texts());
}

#[test]
fn a_number_off_the_steps_is_snapped_once() {
    let (mut app, _) = start::<Unsnapped>();
    assert!(app.shows("0.3 m"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:0.40") && app.shows("0.4 m"), "{:?}", app.screen().texts());
}
