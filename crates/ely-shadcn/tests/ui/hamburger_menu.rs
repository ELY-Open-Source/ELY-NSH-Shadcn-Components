//! 0180 HamburgerMenu: the bars open the drawer; a destination reports it and closes it.

use ely_nsh_shadcn::{hamburger_menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(hamburger_menu().open("open nav").close("close nav").items(vec!["console".into(), "meters".into()]).on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:open nav").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:meters").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}
