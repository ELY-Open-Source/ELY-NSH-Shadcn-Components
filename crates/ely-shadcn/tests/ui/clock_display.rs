//! 0329 ClockDisplay: a press switches 24 to 12 hour with the PM lamp.

use std::time::SystemTime;

use ely_nsh_shadcn::clock_display;
use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            clock_display()
                .label("wall")
                .value(13 * 3600 + 5 * 60 + 9)
                .modes(vec!["24H".into(), "12H".into()])
                .labels(vec!["AM".into(), "PM".into(), "SYNC".into()])
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn press_switches_to_twelve_hour() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    assert!(app.screen().matches("label:wall 13:05:09 24H").unwrap());
    app.press("label:wall 13:05:09 24H").unwrap();
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:wall 01:05:09 PM 12H").unwrap());
}
