//! 0255 RichTextEditor: a tool key presses and holds its state; the count reads the words.

use ely_nsh_shadcn::rich_text_editor;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(
        rich_text_editor()
            .label("log")
            .value("check the bench")
            .tools((0..10).map(|n| SharedString::from(format!("t{n}"))).collect::<Vec<_>>())
            .names(vec!["bold".into(), "italic".into(), "underline".into(), "strike".into(), "code".into(), "heading".into(), "list".into(), "quote".into(), "link".into(), "clear".into()])
            .count("{n} words"),
    )
}

#[test]
fn a_tool_key_holds_its_state() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("3 WORDS"), "{:?}", app.screen().texts());
    app.press("label:bold").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().accessibility_state("label:bold").unwrap().pressed.is_some());
}
