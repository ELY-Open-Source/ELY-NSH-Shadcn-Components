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

#[component]
fn Bare() -> impl IntoElement {
    view().child(transport_key().labels(vec!["play".into(), "pause".into()]))
}

#[test]
fn no_button_without_a_name() {
    start::<Bare>();
}

#[component]
fn Strip() -> impl IntoElement {
    let words = ["play", "pause", "stop", "rec", "rew", "ffwd", "loop"].map(SharedString::from).to_vec();
    view().w(px(288.0)).child(transport_key().labels(words).variant(ely_nsh_shadcn::TransportKeyVariant::Strip).size(ely_nsh_shadcn::Size::Large))
}

#[test]
fn a_strip_fits_a_small_phone() {
    let (app, _) = start::<Strip>();
    let past: Vec<_> = app.screen().layout_nodes().into_iter().map(|n| n.bounds.origin.x.0 + n.bounds.size.width.0).filter(|right| *right > 288.5 && *right < 389.0).collect();
    assert!(past.is_empty(), "{past:?}");
}
