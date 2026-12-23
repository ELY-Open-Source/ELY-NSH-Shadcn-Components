//! 0166 Tabs: a press on a tab shows its panel; closing it falls back to the first.

use ely_nsh_shadcn::{tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(tabs().label("views").tabs(vec!["drums".into(), "bass".into()]).panels(vec!["panel a".into(), "panel b".into()]).close("close {tab}").on_change(move |i: &u32| got.set(*i as i64)).on_close(move |i: &u32| got.set(10 + *i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:bass").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("panel b"), "{:?}", app.screen().texts());
    app.press("label:close bass").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("panel a") && !app.shows("BASS") && app.shows("got:0"), "{:?}", app.screen().texts());
}
