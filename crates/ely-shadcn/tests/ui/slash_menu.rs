//! 0263 SlashMenu: a slash lists the commands, typing narrows them, and return runs the first.

use ely_nsh_shadcn::slash_menu;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            slash_menu()
                .label("note")
                .commands(vec!["HEADING".into(), "TABLE".into(), "DIVIDER".into()])
                .descriptions(vec!["big".into(), "grid".into(), "rule".into()])
                .empty("nothing")
                .on_run(move |i: &u32| said.set(format!("run {i}"))),
        )
}

#[test]
fn return_runs_the_narrowed_command() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:note", "/ta").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("HEADING"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:run 1"), "{:?}", app.screen().texts());
}
