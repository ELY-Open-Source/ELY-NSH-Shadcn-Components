//! 0185 ActionSheet: an action reports its index.

use ely_nsh_shadcn::{action_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(action_sheet().open(true).title("take").actions(vec!["export".into(), "delete".into()]).danger("delete").cancel("cancel").on_select(move |i: &u32| said.set(format!("select {i}"))).on_cancel(move || said.set("cancel".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("label:delete").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
}

#[test]
fn the_first_tab_reaches_an_action_not_the_backdrop() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:select 0"), "{:?}", app.screen().texts());
}

/// The app closes it as it hears of a choice.
#[component]
fn Closing() -> impl IntoElement {
    let (open, said) = (signal(true), signal(String::new()));
    let hear = move |what: String| {
        said.update(|s| s.push_str(&what));
        open.set(false);
    };
    view()
        .child(action_sheet().open(open).title("take").actions(vec!["export".into(), "".into()]).cancel("cancel").on_select(move |i: &u32| hear(format!("select {i};"))).on_cancel(move || hear("cancel;".into())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_choice_is_reported_once() {
    let (mut app, _) = start::<Closing>();
    app.press("label:export").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:select 0;"), "{:?}", app.screen().texts());
}
