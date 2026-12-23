//! 0190 Notification: the action keys and the dismiss key report.

use ely_nsh_shadcn::{notification};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(notification().title("clock locked").body("adat sync").time("2m").actions(vec!["inspect".into(), "mute".into()]).dismiss("dismiss it").unread("unread").lit(true).on_action(move |i: &u32| said.set(format!("action {i}"))).on_dismiss(move || said.set("dismiss".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:unread").unwrap(), "{:?}", app.screen().texts());
    app.press("mute").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:action 1"), "{:?}", app.screen().texts());
    app.press("label:dismiss it").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:dismiss"), "{:?}", app.screen().texts());
}
