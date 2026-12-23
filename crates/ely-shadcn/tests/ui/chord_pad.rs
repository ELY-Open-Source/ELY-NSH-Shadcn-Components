//! 0339 ChordPad: a pad strikes its chord; the strum key toggles.

use ely_nsh_shadcn::chord_pad;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            chord_pad()
                .label("chords")
                .chords(vec!["C".into(), "Dm".into()])
                .value("C")
                .labels(vec!["KEY {key}".into(), "STRUM".into()])
                .on_play(move |i: &u32| said.set(format!("play {i}")))
                .on_strum(move |on: &bool| said.set(format!("strum {on}"))),
        )
}

#[test]
fn pads_play_and_strum_toggles() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("KEY C"), "{:?}", app.screen().texts());
    app.press("label:Dm").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:play 1"), "{:?}", app.screen().texts());
    app.press("label:STRUM").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:strum true"), "{:?}", app.screen().texts());
}
