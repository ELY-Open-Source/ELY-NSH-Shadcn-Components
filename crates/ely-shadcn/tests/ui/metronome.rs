//! 0337 Metronome: start runs it; the signature key cycles the meter and the beat lamps follow.

use ely_nsh_shadcn::metronome;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            metronome()
                .label("click")
                .meters(vec!["4/4".into(), "3/4".into()])
                .labels(vec!["START".into(), "STOP".into(), "{value} BPM".into(), "Beat {beat} of {total}".into()])
                .on_play(move |on: &bool| said.set(format!("play {on}")))
                .on_meter(move |i: &u32| said.set(format!("meter {i}"))),
        )
}

#[test]
fn start_and_meter_change() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:Beat 4 of 4").unwrap());
    app.press("label:START").unwrap();
    assert!(app.shows("said:play true"), "{:?}", app.screen().texts());
    app.press("label:4/4").unwrap();
    assert!(app.shows("said:meter 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:Beat 3 of 3").unwrap());
}

#[component]
fn Bare() -> impl IntoElement {
    metronome().label("click")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[test]
fn a_screen_reader_can_read_and_step_it() {
    let (_, seen) = crate::start::<Probe>();
    assert_eq!(crate::stuck_adjustables(&seen.lock().unwrap()), Vec::<String>::new());
}
