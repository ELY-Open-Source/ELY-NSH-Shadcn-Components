//! 0192 Banner: the action and close keys report.

use ely_nsh_shadcn::{banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(banner().message("firmware ready").action("update").dismiss("close banner").on_action(move || said.set("action".into())).on_dismiss(move || said.set("dismiss".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("label:update").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:action"), "{:?}", app.screen().texts());
    app.press("label:close banner").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:dismiss"), "{:?}", app.screen().texts());
}
