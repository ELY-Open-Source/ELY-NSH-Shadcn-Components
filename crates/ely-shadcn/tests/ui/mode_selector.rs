//! 0360 ModeSelector: the MODE key steps to the next mode; a legend press jumps.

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
                .modes(vec!["SYNTH".into(), "DRUM".into(), "TAPE".into()])
                .labels(vec!["MODE".into(), "Mode: {mode}".into()])
                .on_change(move |m: &u32| said.set(format!("mode {m}"))),
        )
}

#[test]
fn key_steps_and_legend_jumps() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:modes").unwrap());
    app.press("text:MODE").unwrap();
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
    app.press("label:SYNTH").unwrap();
    assert!(app.shows("said:mode 0"), "{:?}", app.screen().texts());
    app.press("label:TAPE").unwrap();
    assert!(app.shows("said:mode 2"), "{:?}", app.screen().texts());
}
