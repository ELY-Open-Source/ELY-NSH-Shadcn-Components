//! Conventions every component follows: durations from tokens, zero under reduce motion.

use ely_nsh_shadcn::motion;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    text(move || format!("fast:{}", motion::duration(80.0)()))
}

#[test]
fn reduce_motion_zeroes_durations() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("fast:80"));
    app.set_environment("reduce motion", |e| e.reduce_motion = true).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("fast:0"));
}
