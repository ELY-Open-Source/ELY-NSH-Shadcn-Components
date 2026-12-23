//! 0232 VideoPlayer: the full-screen key lifts the picture into an overlay and its twin brings it back; the play key reports; the faded controls come back for the keyboard.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::video_player;
use nsh_core::{MountItem, animation::{AnimationOp, AnimationProp}, platform::Os, prelude::*, time::Clock};
use nsh_testing::Headless;

use crate::{Seen, button_wrappers, inside, start, start_on};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            video_player()
                .src("bench.mp4")
                .title("bench")
                .labels(names("play pause back fwd set rail mute unmute full leave capon capoff wait"))
                .cues(names("one two"))
                .times(vec![0.0, 4.0])
                .on_play(move |p: &bool| said.set(format!("play {p}")))
                .on_fullscreen(move |f: &bool| said.set(format!("full {f}"))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn full_screen_goes_and_comes_back() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("one"), "{:?}", app.screen().texts());
    app.press("label:play").unwrap();
    assert!(app.shows("said:play true"));
    app.press("label:full").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:full true"));
    app.press("label:leave").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:full false"), "{:?}", app.screen().texts());
}

#[test]
fn the_picture_is_no_button_around_its_keys() {
    let (mut app, seen) = start::<Probe>();
    app.press("label:full").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(button_wrappers(&seen.lock().unwrap()), []);
}

#[test]
fn the_first_tab_reaches_a_key_not_the_picture() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:unmute").unwrap(), "{:?}", app.screen().accessibility(None));
}

/// The value the opacity around the pause key was last set to.
fn shown((app, seen): &(Headless, Seen)) -> f32 {
    let (key, items) = (app.screen().id("label:pause").unwrap(), seen.lock().unwrap());
    let fade = items.iter().rev().find_map(|item| match item {
        MountItem::AnimationBindings { id, bindings } if inside(&items, *id).contains(&key) => bindings.iter().find(|b| b.0 == AnimationProp::Opacity).map(|b| b.1),
        _ => None,
    }).unwrap();
    items.iter().rev().find_map(|item| match item {
        MountItem::Animation(AnimationOp::CreateValue { node, value } | AnimationOp::Set { node, value }) if *node == fade => Some(*value),
        _ => None,
    }).unwrap()
}

/// The probe on `os` without motion, playing until its controls would fade.
fn playing(os: Os, screen_reader: bool) -> (Headless, Seen) {
    let (mut app, seen) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.set_environment("platform", |e| (e.os, e.reduce_motion, e.screen_reader) = (os, true, screen_reader)).unwrap();
    app.press("label:play").unwrap();
    app.run_for(Duration::from_secs(4)).unwrap();
    (app, seen)
}

#[test]
fn the_focus_coming_in_wakes_the_controls() {
    let mut probe = playing(Os::MacOs, false);
    assert_eq!(shown(&probe), 0.0);
    probe.0.press_key("tab").unwrap();
    assert_eq!(shown(&probe), 1.0);
}

#[test]
fn a_key_inside_wakes_the_controls_again() {
    let mut probe = playing(Os::Linux, false);
    probe.0.press_key("tab").unwrap();
    probe.0.run_for(Duration::from_secs(4)).unwrap();
    assert_eq!(shown(&probe), 0.0);
    probe.0.press_key("tab").unwrap();
    assert_eq!(shown(&probe), 1.0);
}

#[test]
fn the_controls_stay_while_a_screen_reader_runs() {
    let mut probe = playing(Os::Ios, true);
    assert_eq!(shown(&probe), 1.0);
    probe.0.set_environment("no reader", |e| e.screen_reader = false).unwrap();
    probe.0.press("label:pause").unwrap();
    probe.0.press("label:play").unwrap();
    probe.0.run_for(Duration::from_secs(4)).unwrap();
    assert_eq!(shown(&probe), 0.0);
    probe.0.set_environment("reader", |e| e.screen_reader = true).unwrap();
    assert_eq!(shown(&probe), 1.0);
}
