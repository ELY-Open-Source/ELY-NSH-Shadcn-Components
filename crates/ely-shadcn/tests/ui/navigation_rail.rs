//! 0173 NavigationRail: a destination reports its index; the action plate reports itself.

use ely_nsh_shadcn::{navigation_rail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(navigation_rail().label("rail").items(vec!["mix".into(), "patch".into()]).action("rec").menu("wide").on_change(move |i: &u32| got.set(*i as i64)).on_action(move || got.set(9))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:patch").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
    app.press("label:rec").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:9"), "{:?}", app.screen().texts());
}
