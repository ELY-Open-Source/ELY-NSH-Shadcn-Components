//! 0136 KeyValueEditor: a repeated key shows the note; values and removals report the pairs.

use ely_nsh_shadcn::key_value_editor;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            key_value_editor()
                .title("env")
                .key_label("key")
                .value_label("value")
                .pairs(vec!["A=1".into(), "B=2".into(), "A=3".into()])
                .add("add")
                .remove("drop {name}")
                .duplicate("repeated key")
                .on_change(move |p: &Vec<String>| said.set(p.join(","))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn flags_repeats_and_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("repeated key"), "{:?}", app.screen().texts());
    app.type_text("label:B", "9").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:A=1,B=29,A=3"), "{:?}", app.screen().texts());
    app.press("label:drop B").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:A=1,A=3"), "{:?}", app.screen().texts());
}
