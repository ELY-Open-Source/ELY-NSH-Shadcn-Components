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

#[component]
fn Coarse() -> impl IntoElement {
    let given = signal(0.0_f64);
    view()
        .p(px(40.0))
        .child(scrubbable_number().label("half").value(given).range(NumberRange::new(0.0, 100.0, 50.0)).format("{value} h"))
        .child(scrubbable_number().label("end").value(0.7).range(NumberRange::new(0.0, 0.7, 0.2)).format("{value} e"))
        .child(view().size(px(44.0)).role(nsh_core::AccessibilityRole::Button).label("next").focusable(true).on_press(move || given.set(100.0)))
}

#[test]
fn a_drag_back_to_where_it_was_lets_go() {
    let (mut app, _) = start::<Coarse>();
    app.drag("label:half", point(px(16.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("100 h"), "{:?}", app.screen().texts());
}

#[test]
fn a_number_at_the_end_of_an_uneven_range_stays() {
    let (app, _) = start::<Coarse>();
    assert!(app.shows("0.7 e"), "{:?}", app.screen().texts());
}

/// A range no whole number of steps long, and one without a step.
#[component]
fn Uneven() -> impl IntoElement {
    let one = |label: &'static str, value: f64, range: NumberRange| scrubbable_number().label(label).value(value).range(range).format(format!("{label} {{value}}"));
    view().p(px(40.0)).gap(px(40.0)).child(one("cut", 0.7, NumberRange::new(0.0, 0.7, 0.2))).child(one("free", 0.5, NumberRange::new(0.0, 1.0, 0.0)))
}

#[test]
fn the_buttons_step_as_the_keys_do() {
    let (mut app, seen) = start::<Uneven>();
    let small: Vec<_> = {
        let items = seen.lock().unwrap();
        app.screen().layout_nodes().iter().filter(|n| crate::listens(&items, n.id, nsh_core::EventKind::Press)).map(|n| n.id).collect()
    };
    assert_eq!(small.len(), 4, "a minus and a plus each");
    for (button, reads) in [(small[0], "cut 0.6"), (small[1], "cut 0.7"), (small[3], "free 0.51")] {
        app.press(&format!("view:{}", button)).unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows(reads), "{reads}: {:?}", app.screen().texts());
    }
}

/// Ranges on which an `f32` between the key and the number shows: no step, an unusable one, more digits than it holds.
#[component]
fn Precise() -> impl IntoElement {
    let one = |label: &'static str, value: f64, range: NumberRange| scrubbable_number().label(label).value(value).range(range).format(format!("{label} {{value}}"));
    view()
        .p(px(40.0))
        .gap(px(40.0))
        .child(one("free", 50.1, NumberRange::new(0.0, 100.0, 0.0)))
        .child(one("fine", 0.1234567891, NumberRange::new(0.0, 1.0, 0.0)))
        .child(one("endless", 0.5, NumberRange::new(0.0, 1.0, f64::INFINITY)))
        .child(one("huge", 1_000_000_001.0, NumberRange::new(0.0, 2e9, 1.0)))
}

#[test]
fn a_key_and_a_button_reach_the_same_number() {
    let read = |app: &nsh_testing::Headless, name: &str| app.screen().texts().iter().find(|t| t.strip_prefix(name).is_some_and(|t| t.starts_with(' '))).unwrap().to_string();
    let names = ["free", "fine", "endless", "huge"];
    let (mut pressed, seen) = start::<Precise>();
    let before = names.map(|n| read(&pressed, n));
    let buttons: Vec<_> = {
        let items = seen.lock().unwrap();
        pressed.screen().layout_nodes().iter().filter(|n| crate::listens(&items, n.id, nsh_core::EventKind::Press)).map(|n| n.id).collect()
    };
    let (mut keyed, _) = start::<Precise>();
    keyed.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for i in 0..names.len() {
        pressed.press(&format!("view:{}", buttons[i * 2 + 1])).unwrap();
        keyed.press_key("tab").unwrap();
        keyed.press_key("right").unwrap();
    }
    assert!(pressed.settle() && keyed.settle(), "the app never settled");
    let (by_button, by_key) = (names.map(|n| read(&pressed, n)), names.map(|n| read(&keyed, n)));
    assert_eq!(by_button, by_key);
    assert!((0..names.len()).all(|i| before[i] != by_key[i]), "{before:?} {by_key:?}");
}
