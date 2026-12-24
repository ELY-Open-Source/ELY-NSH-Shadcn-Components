//! 0340 ClipLauncher: a launched clip and a stop land on the next bar.

use ely_nsh_shadcn::clip_launcher;
use std::time::{Duration, SystemTime};

use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            clip_launcher()
                .label("clips")
                .tracks(vec!["DRUMS".into(), "BASS".into()])
                .clips(vec!["BEAT".into(), "".into(), "SUB".into(), "LINE".into()])
                .labels(vec!["SCN {n}".into(), "EMPTY".into(), "Stop {track} track".into()])
                .on_launch(move |e: &ely_nsh_shadcn::ClipLauncherEvent| {
                    if let ely_nsh_shadcn::ClipLauncherEvent::Launch(t, s) = e {
                        said.set(format!("launch {t} {s}"))
                    }
                })
                .on_stop(move |t: &u32| said.set(format!("stop {t}"))),
        )
}

#[test]
fn launch_and_stop_land_on_the_bar() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:BEAT").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
    app.run_for(Duration::from_millis(2000)).unwrap();
    assert!(app.shows("said:launch 0 0"), "{:?}", app.screen().texts());
    app.press("label:Stop DRUMS track").unwrap();
    app.run_for(Duration::from_millis(2000)).unwrap();
    assert!(app.shows("said:stop 0"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    clip_launcher().label("clips").tracks(vec!["DRUMS".into()]).clips(vec!["BEAT".into(), "".into()])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Emptied() -> impl IntoElement {
    let (said, gone) = (signal(String::new()), signal(false));
    set_timeout(Duration::from_millis(500), move || gone.set(true));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(clip_launcher().label("clips").tracks(vec!["DRUMS".into()]).clips(move || vec![if gone.get() { "".into() } else { "BEAT".into() }]).labels(vec!["".into(), "EMPTY".into()]).on_launch(move |_: &ely_nsh_shadcn::ClipLauncherEvent| said.set("launch".into())))
}

#[test]
fn a_clip_gone_before_its_bar_never_starts() {
    let (mut app, _) = start_on::<Emptied>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:BEAT").unwrap();
    app.run_for(Duration::from_millis(2500)).unwrap();
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
}
