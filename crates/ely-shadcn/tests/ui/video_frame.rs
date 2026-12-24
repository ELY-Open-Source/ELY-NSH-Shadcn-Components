//! 0096 VideoFrame: the button pauses and resumes; the badge and the button's name follow; the parts without a text do not show.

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
fn button_pauses_and_resumes() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.shows("live") && app.shows("bench") && app.shows("tc 00:00:00"), "{:?}", app.screen().texts());
    app.press("label:pause").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("paused:true") && app.shows("paused") && !app.shows("live"), "{:?}", app.screen().texts());
    app.press("label:play").unwrap();
    assert!(app.settle());
    assert!(app.shows("paused:false") && app.shows("live"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(video_frame().src("asset:/feed.mp4").pause("pause"))
}

#[test]
fn missing_texts_leave_nothing() {
    let (app, _) = start_on::<Bare>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().texts().iter().all(|t| t.is_empty()), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:button"), Ok(0), "a button that would lose its name after a press is not there");
}

#[test]
fn the_ground_under_the_badge_is_as_round_as_it() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    let nodes = app.screen().layout_nodes();
    let up = |id| nodes.iter().find(|n| n.id == id).unwrap().parent;
    let pill = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "live")).unwrap().parent;
    let radius = |id| app.screen().view_style(&format!("view:{id}")).unwrap().unwrap().corner_radii;
    assert_eq!(radius(up(pill)), radius(pill));
}

#[component]
fn Losing() -> impl IntoElement {
    let (said, play) = (signal(Vec::<bool>::new()), signal(SharedString::from("play")));
    view()
        .child(video_frame().src("asset:/feed.mp4").play(play).pause("pause").on_pause(move |p: &bool| said.update(|s| s.push(*p))))
        .child(text(move || format!("said:{:?}", said.get())))
        .child(view().focusable(false).on_press(move || play.update(|p| *p = if p.is_empty() { "play".into() } else { "".into() })).p(px(16.0)).child(text("swap")))
}

#[test]
fn a_video_that_loses_its_button_plays_on() {
    let (mut app, _) = start_on::<Losing>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("label:pause").unwrap();
    app.press("text:swap").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[true, false]"), "{:?}", app.screen().texts());
    app.press("text:swap").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:pause"), Ok(1), "it plays when the button is back");
}
