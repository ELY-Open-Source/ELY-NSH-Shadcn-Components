//! 0163 NavBar: on a phone the destinations sit in the menu key's list; choosing one reports it.

use ely_nsh_shadcn::{nav_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(nav_bar().label("top").title("unit").items(vec!["mix".into(), "patch".into(), "meters".into()]).menu("open menu").on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:open menu").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:meters").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}
