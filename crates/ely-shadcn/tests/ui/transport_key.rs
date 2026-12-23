//! 0315 TransportKey: play turns into pause; record arms.

use ely_nsh_shadcn::transport_key;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            transport_key()
                .labels(vec!["play".into(), "pause".into(), "stop".into(), "rec".into(), "rew".into(), "ffwd".into(), "loop".into(), "armed".into()])
                .on_play(move || said.set("play".into()))
                .on_pause(move || said.set("pause".into()))
                .on_record(move |on: &bool| said.set(format!("record {on}"))),
        )
}

#[test]
fn play_turns_into_pause() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:play").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:play"), "{:?}", app.screen().texts());
    app.press("label:pause").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:pause"), "{:?}", app.screen().texts());
    app.press("label:rec").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:record true"), "{:?}", app.screen().texts());
}
