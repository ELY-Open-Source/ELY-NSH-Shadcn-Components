//! 0167 Menu: the key opens the rows; choosing one reports its group and index.

use ely_nsh_shadcn::{menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(menu().label("actions").trigger("strip").groups(vec!["preset".into(), "channel".into()]).items(vec![vec!["save".into(), "copy".into()], vec!["lock".into()]]).on_select(move |e: &ely_nsh_shadcn::MenuEvent| {
        let ely_nsh_shadcn::MenuEvent::Select(a, b) = e;
        got.set((*a * 10 + *b) as i64);
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:actions").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:lock").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:10"), "{:?}", app.screen().texts());
}
