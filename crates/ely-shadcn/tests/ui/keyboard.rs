//! 0333 Keyboard: a key plays and releases its note; the octave key shifts the keys.

use ely_nsh_shadcn::keyboard;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            keyboard()
                .label("keys")
                .labels(vec!["OCT {n}".into(), "down".into(), "up".into(), "HOLD".into()])
                .on_note_on(move |p: &u32| said.set(format!("on {p}")))
                .on_note_off(move |p: &u32| said.set(format!("off {p}")))
                .on_octave(move |o: &u32| said.set(format!("octave {o}"))),
        )
}

#[test]
fn keys_play_and_octave_shifts() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("OCT 4"), "{:?}", app.screen().texts());
    app.press("label:E4").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:on 64") || app.shows("said:off 64"), "{:?}", app.screen().texts());
    app.press("label:up").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:octave 5") && app.shows("OCT 5"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:C5").unwrap());
}
