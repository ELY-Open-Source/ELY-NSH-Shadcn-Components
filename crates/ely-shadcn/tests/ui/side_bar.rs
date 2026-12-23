//! 0164 SideBar: a press on a row reports it.

use ely_nsh_shadcn::{side_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(side_bar().label("side").sections(vec!["signal".into(), "system".into()]).items(vec!["mixer".into(), "clock".into(), "presets".into()]).members(vec![0, 0, 1]).on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:presets").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}
