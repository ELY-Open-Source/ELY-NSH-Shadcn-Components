//! 0263 SlashMenu: a slash lists the commands, typing narrows them, return runs the first and escape takes the slash out.

use ely_nsh_shadcn::{SlashMenuVariant, slash_menu};
use nsh_core::prelude::*;

use crate::start;

fn line(value: &'static str, variant: SlashMenuVariant) -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            slash_menu()
                .label("note")
                .value(value)
                .commands(vec!["Heading".into(), "Code block".into(), "Divider".into()])
                .descriptions(vec!["big".into(), "mono".into(), "rule".into()])
                .empty("nothing")
                .variant(variant)
                .on_change(move |t: &String| said.set(format!("[{t}]")))
                .on_run(move |i: &u32| said.update(|s| *s += &format!(" run {i}"))),
        )
}

#[component]
fn Closed() -> impl IntoElement {
    line("", SlashMenuVariant::List)
}

#[component]
fn Open() -> impl IntoElement {
    line("a /", SlashMenuVariant::Grid)
}

#[test]
fn return_runs_the_narrowed_command() {
    let (mut app, _) = start::<Closed>();
    app.type_text("label:note", "/codeb").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("Heading") && app.shows("Code block"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[] run 1") && !app.shows("Code block"), "{:?}", app.screen().texts());
}

#[test]
fn no_match_says_so() {
    let (mut app, _) = start::<Closed>();
    app.type_text("label:note", "/zz").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("nothing"), "{:?}", app.screen().texts());
}

#[test]
fn a_slash_at_the_end_opens_the_menu_and_escape_takes_it_out() {
    let (mut app, _) = start::<Open>();
    assert!(app.shows("Divider") && app.shows("rule"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[a ]") && !app.shows("Divider"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::slash_menu().label("line").value("/").commands(vec!["Heading".into()])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
