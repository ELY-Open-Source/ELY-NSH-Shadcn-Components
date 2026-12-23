//! 0079 Skeleton: screen readers hear the label, busy, while it stands in; no number of lines makes it endless.

use ely_nsh_shadcn::skeleton;
use std::time::SystemTime;

use nsh_core::{MountItem, animation::AnimationOp, prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    view().child(skeleton().label("loading panel").lines(4))
}

#[test]
fn reads_the_label() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("label:loading panel").unwrap());
    assert!(app.screen().accessibility_state("label:loading panel").unwrap().busy);
}

#[component]
fn Endless() -> impl IntoElement {
    view().child(skeleton().label("loading log").lines(4000))
}

#[test]
fn it_has_a_hundred_lines_at_most() {
    let (app, _) = start_on::<Endless>(Clock::manual(SystemTime::UNIX_EPOCH));
    let id = app.screen().id("label:loading log").unwrap();
    let nodes = app.screen().layout_nodes();
    let shape = nodes.iter().find(|n| n.parent == id).unwrap().id;
    assert_eq!(nodes.iter().filter(|n| n.parent == shape).count(), 100);
}

#[test]
fn it_stops_pulsing_once_motion_is_reduced() {
    let (mut app, seen) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    seen.lock().unwrap().clear();
    app.set_environment("reduce motion", |e| e.reduce_motion = true).unwrap();
    let whole = seen.lock().unwrap().iter().any(|item| matches!(item, MountItem::Animation(AnimationOp::Set { value, .. }) if *value == 1.0));
    assert!(whole, "{:?}", seen.lock().unwrap());
}
