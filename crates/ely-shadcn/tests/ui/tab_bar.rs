//! 0165 TabBar: a press on a tab reports it.

use ely_nsh_shadcn::{tab_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(tab_bar().label("sections").items(vec!["mix".into(), "patch".into(), "scope".into()]).on_change(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:scope").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}
