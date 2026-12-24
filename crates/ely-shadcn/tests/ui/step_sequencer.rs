//! 0331 StepSequencer: a tap toggles a step on a track or the accent row.

use ely_nsh_shadcn::step_sequencer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            step_sequencer()
                .label("seq")
                .tracks(vec!["KICK".into()])
                .values(vec![0b1])
                .labels(vec!["{track} step {step}".into(), "ACC".into()])
                .on_toggle(move |e: &ely_nsh_shadcn::StepSequencerEvent| {
                    let ely_nsh_shadcn::StepSequencerEvent::Toggle(t, s, on) = e;
                    said.set(format!("toggle {t} {s} {on}"))
                }),
        )
}

#[test]
fn tap_toggles_a_step() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:KICK step 2").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:toggle 0 1 true"), "{:?}", app.screen().texts());
    app.press("label:KICK step 1").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:toggle 0 0 false"), "{:?}", app.screen().texts());
    app.press("label:ACC step 3").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:toggle 1 2 true"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    step_sequencer().label("seq").tracks(vec!["KICK".into()])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}
