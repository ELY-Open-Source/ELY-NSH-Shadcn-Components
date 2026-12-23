//! 0186 Popover: the key opens the card; its close key shuts it.

use ely_nsh_shadcn::{popover};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(popover().trigger("clock").title("tcxo").close("close info").on_toggle(move |on: &bool| said.set(format!("open {on}"))).child(text("locked"))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("label:clock").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("locked"), "{:?}", app.screen().texts());
    app.press("label:close info").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:open false"), "{:?}", app.screen().texts());
}
