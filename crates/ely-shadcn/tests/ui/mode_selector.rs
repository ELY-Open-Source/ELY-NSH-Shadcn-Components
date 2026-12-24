//! 0360 ModeSelector: the button steps to the next mode; a press on a mode takes it.

use ely_nsh_shadcn::mode_selector;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            mode_selector()
                .label("modes")
                .modes(vec!["Synth".into(), "Drums".into(), "Tape".into()])
                .labels(vec!["Mode".into(), "Mode: {mode}".into()])
                .on_change(move |m: &u32| said.set(format!("mode {m}"))),
        )
}

#[test]
fn button_steps_and_mode_jumps() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:modes").unwrap());
    app.press("text:Mode").unwrap();
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
    app.press("label:Synth").unwrap();
    assert!(app.shows("said:mode 0"), "{:?}", app.screen().texts());
    app.press("label:Tape").unwrap();
    assert!(app.shows("said:mode 2"), "{:?}", app.screen().texts());
}

fn selector(modes: [&'static str; 4], value: u32) -> impl IntoElement {
    let said = signal(String::new());
    let modes = mode_selector().label("modes").modes(modes.map(SharedString::from).to_vec()).value(value).labels(vec!["Next".into(), "Mode: {mode}".into()]);
    view().child(text(move || format!("said:{}", said.get()))).child(modes.on_change(move |m: &u32| said.set(format!("mode {m}"))))
}

#[component]
fn Gappy() -> impl IntoElement {
    selector([" ", "Synth", "", "Drums"], 2)
}

#[component]
fn Nameless() -> impl IntoElement {
    selector(["", " ", "", ""], 1)
}

#[test]
fn a_mode_without_a_name_is_left_out_and_stepped_over() {
    let (mut app, _) = start::<Gappy>();
    assert_eq!(app.screen().count("role:button"), Ok(3), "{:?}", app.screen().texts());
    assert!(app.screen().selected("label:Synth").unwrap(), "the mode before the nameless one is in use");
    for mode in [3, 1, 3] {
        app.press("text:Next").unwrap();
        assert!(app.shows(&format!("said:mode {mode}")), "{:?}", app.screen().texts());
    }
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    for (key, mode) in [("down", 1), ("up", 3), ("up", 1)] {
        app.press_key(key).unwrap();
        assert!(app.shows(&format!("said:mode {mode}")), "{key}: {:?}", app.screen().texts());
    }
}

#[test]
fn modes_without_any_name_leave_no_button() {
    let (app, seen) = start::<Nameless>();
    assert_eq!(app.screen().count("role:button"), Ok(0), "{:?}", app.screen().texts());
    let read = seen.lock().unwrap().iter().any(|item| matches!(item, nsh_core::MountItem::ViewProps { props, .. } if props.accessibility.value.is_some()));
    assert!(!read, "no mode is in use, yet a value is read");
}
