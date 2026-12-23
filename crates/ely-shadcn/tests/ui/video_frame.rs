//! 0096 VideoFrame: the key pauses and resumes; the state tag and the key's name follow.

use std::time::SystemTime;

use ely_nsh_shadcn::video_frame;
use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let paused = signal(false);
    view()
        .child(video_frame().src("asset:/feed.mp4").title("bench").timecode("tc {t}").live("live").paused("paused").play("play").pause("pause").on_pause(move |p: &bool| paused.set(*p)))
        .child(text(move || format!("paused:{}", paused.get())))
}

#[test]
fn key_pauses() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.shows("live") && app.shows("tc 00:00:00"), "{:?}", app.screen().texts());
    app.press("label:pause").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("paused:true") && app.shows("paused"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:play").unwrap());
}
