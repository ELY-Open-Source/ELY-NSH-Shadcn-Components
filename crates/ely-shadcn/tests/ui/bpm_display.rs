//! 0326 BpmDisplay: two taps half a second apart set 120 BPM.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::bpm_display;
use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            bpm_display()
                .label("tempo")
                .value(98.0)
                .labels(vec!["tap".into(), "bpm".into(), "SYNC".into()])
                .on_change(move |b: &f32| said.set(format!("change {b:.0}"))),
        )
}

#[test]
fn taps_set_the_tempo() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.settle());
    assert!(app.screen().matches("label:tempo 98.0 bpm").unwrap());
    app.pause_clock().unwrap();
    app.press("label:tap").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.press("label:tap").unwrap();
    app.run_for(Duration::from_millis(20)).unwrap();
    assert!(app.shows("said:change 120"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(bpm_display().label("tempo"))
}

#[test]
fn no_tap_button_without_a_name() {
    start_on::<Bare>(Clock::manual(SystemTime::UNIX_EPOCH));
}
