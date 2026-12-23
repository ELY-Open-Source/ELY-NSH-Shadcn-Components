//! 0165 TabBar: a press on a tab reports it and marks it; its count is announced in words.

use ely_nsh_shadcn::tab_bar;
use nsh_core::{AccessibilityCurrent, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(tab_bar().label("sections").items(vec!["mix".into(), "patch".into(), "scope".into()]).badges(vec![0, 4]).badge("{n} alerts").current(7).on_change(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:scope").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:scope").unwrap().current, Some(AccessibilityCurrent::Page));
}

#[test]
fn only_a_tab_with_a_count_says_one() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:4 alerts").unwrap() && !app.screen().matches("label:0 alerts").unwrap(), "{:?}", app.screen().texts());
}
