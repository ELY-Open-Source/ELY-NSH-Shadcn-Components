//! 0136 KeyValueEditor: a repeated key shows the note; values and removals report the pairs; an app that hands the pairs back changes nothing.

use ely_nsh_shadcn::{
    key_value_editor,
    tokens::{space, stroke},
};
use nsh_core::prelude::*;

use crate::{blanks, start};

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
    assert_eq!(app.screen().count("role:table").unwrap(), 1, "screen readers find the pairs as a table");
    assert!(app.shows("repeated key"), "{:?}", app.screen().texts());
    app.type_text("label:B", "9").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:A=1,B=29,A=3"), "{:?}", app.screen().texts());
    app.press("label:drop B").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:A=1,A=3"), "{:?}", app.screen().texts());
}

#[component]
fn Wide() -> impl IntoElement {
    let editor = key_value_editor().title("env").key_label("key").value_label("value").pairs(vec!["A=1".into()]).add("add").remove("drop {name}");
    view().child(scroll().horizontal().child(view().w(px(600.0)).child(editor)))
}

#[test]
fn the_headings_stand_over_their_fields() {
    let (app, _) = start::<Wide>();
    let x = |selector: &str| app.screen().layout(selector).unwrap().unwrap().bounds.origin.x.0;
    let inset = (space::S3 + stroke::BORDER).0;
    for (heading, field) in [("text:key", "label:key"), ("text:value", "label:A")] {
        assert!((x(field) - inset - x(heading)).abs() < 0.5, "{heading} at {} over a field at {}", x(heading), x(field) - inset);
    }
}

#[component]
fn Echo() -> impl IntoElement {
    let pairs = signal(vec![SharedString::from("A=1")]);
    view()
        .child(
            key_value_editor()
                .title("env")
                .key_label("key")
                .value_label("value")
                .pairs(pairs)
                .add("add")
                .remove("drop {name}")
                .duplicate("repeated key")
                .on_change(move |p: &Vec<String>| pairs.set(p.iter().map(|p| p.clone().into()).collect())),
        )
        .child(text("clear").focusable(false).on_press(move || pairs.set(vec![])).p(px(16.0)))
        .child(text(move || format!("said:{}", pairs.with(|p| p.join(",")))))
}

#[test]
fn a_new_row_takes_a_key_without_a_join_and_a_value() {
    let (mut app, _) = start::<Echo>();
    app.press("add").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:A=1,="), "{:?}", app.screen().texts());
    app.type_text("label:value", "2").unwrap();
    assert!(app.settle());
    app.type_text("label:key >> nth=1", "B=").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:A=1,B=2"), "{:?}", app.screen().texts());
    assert!(!app.shows("repeated key"));
    app.press("text:clear").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && !app.screen().matches("label:drop A").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(key_value_editor().title("env").key_label("key").value_label("value").pairs(vec!["A=1".into(), "A=2".into()]))
}

#[test]
fn a_repeated_key_without_a_note_leaves_no_line() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blanks(&app)), (0, 0), "{:?}", app.screen().texts());
}
