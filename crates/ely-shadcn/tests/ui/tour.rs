//! 0195 Tour: start, next and done walk the stops.

use ely_nsh_shadcn::{tour};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(tour().start("start").targets(vec!["gain".into(), "clock".into()]).titles(vec!["gain stage".into(), "clock source".into()]).bodies(vec!["one".into(), "two".into()]).counter("step {n} of {total}").keys(vec!["back".into(), "next".into(), "skip".into(), "done".into()]).on_step(move |i: &u32| said.set(format!("step {i}"))).on_finish(move || said.set("finish".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("start").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("step 1 of 2"), "{:?}", app.screen().texts());
    app.press("next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:step 1"), "{:?}", app.screen().texts());
    app.press("done").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:finish"), "{:?}", app.screen().texts());
}
