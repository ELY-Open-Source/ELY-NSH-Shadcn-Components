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
