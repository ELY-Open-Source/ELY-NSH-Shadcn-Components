//! 0336 TempoTap: two taps half a second apart set 120 BPM; reset clears it.

use ely_nsh_shadcn::tempo_tap;
use std::time::{Duration, SystemTime};

use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            tempo_tap()
                .label("pad")
                .labels(vec!["TAP".into(), "{value} BPM".into(), "HINT".into(), "reset".into()])
                .on_change(move |b: &f32| said.set(format!("change {b:.0}")))
                .on_reset(move || said.set("reset".into())),
        )
}

#[test]
fn taps_set_tempo_and_reset_clears() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    assert!(app.shows("HINT"), "{:?}", app.screen().texts());
    app.press("label:pad HINT").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.press("label:pad HINT").unwrap();
    app.run_for(Duration::from_millis(20)).unwrap();
    assert!(app.shows("said:change 120") && app.shows("120.0 BPM"), "{:?}", app.screen().texts());
    app.press("label:reset").unwrap();
    app.run_for(Duration::from_millis(20)).unwrap();
    assert!(app.shows("said:reset") && app.shows("HINT"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    tempo_tap().label("pad")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Hostile() -> impl IntoElement {
    tempo_tap().label("pad").labels(vec!["TAP".into(), "{value} BPM".into(), "HINT".into(), "reset".into()]).value(f32::INFINITY)
}

#[test]
fn an_endless_tempo_is_the_fastest() {
    let (app, _) = crate::start::<Hostile>();
    assert!(app.shows("300.0 BPM"), "{:?}", app.screen().texts());
}
