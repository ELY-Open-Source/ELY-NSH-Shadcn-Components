//! 0197 InlineConfirm: the key turns into its question; confirm shows the done line.

use ely_nsh_shadcn::{inline_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(inline_confirm().action("erase slot").prompt("erase it?").confirm("yes").cancel("no").done("erased").on_confirm(move || said.set("confirm".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("erase slot").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("erase it?"), "{:?}", app.screen().texts());
    app.press("yes").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("erased"), "{:?}", app.screen().texts());
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:confirm"), "{:?}", app.screen().texts());
}
