//! 0179 AppSwitcher: the key opens the apps; choosing another reports it.

use ely_nsh_shadcn::{app_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(app_switcher().label("apps").apps(vec!["mixer".into(), "patchbay".into()]).open("switch to {app}").on_switch(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:apps").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:switch to patchbay").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}
