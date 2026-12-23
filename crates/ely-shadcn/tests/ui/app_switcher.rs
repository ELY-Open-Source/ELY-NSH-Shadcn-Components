//! 0179 AppSwitcher: the button opens the apps; choosing another reports it; the one in use only closes the menu.

use std::time::Duration;

use ely_nsh_shadcn::app_switcher;
use nsh_core::prelude::*;

use crate::{past_edges, start};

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

#[test]
fn a_press_on_the_app_in_use_closes_the_menu_alone() {
    let (mut app, seen) = start::<Probe>();
    app.press("label:apps").unwrap();
    assert!(app.settle());
    assert_eq!(past_edges(&app, &seen.lock().unwrap()), Vec::<String>::new());
    assert!(app.shows("mi") && app.shows("pa"), "without icons the apps show their letters: {:?}", app.screen().texts());
    app.press("label:switch to mixer").unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
    assert!(app.shows("got:-1") && !app.shows("patchbay"), "{:?}", app.screen().texts());
}

#[component]
fn Lost() -> impl IntoElement {
    app_switcher().label("apps").apps(vec!["mixer".into()]).current(5)
}

#[test]
fn an_app_that_is_not_there_leaves_the_heading_on_the_button() {
    let (mut app, _) = start::<Lost>();
    assert!(app.shows("apps"), "{:?}", app.screen().texts());
    app.press("label:apps").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:mixer").unwrap(), "without `open` an app says its name");
}
