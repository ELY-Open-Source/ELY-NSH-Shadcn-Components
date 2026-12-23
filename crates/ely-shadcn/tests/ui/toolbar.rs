//! 0175 Toolbar: a tool reports its index.

use ely_nsh_shadcn::{toolbar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(toolbar().label("tools").tools(vec!["play".into(), "stop".into(), "cut".into()]).groups(vec!["transport".into(), "edit".into()]).members(vec![0, 0, 1]).more("more").on_use(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:cut").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}
