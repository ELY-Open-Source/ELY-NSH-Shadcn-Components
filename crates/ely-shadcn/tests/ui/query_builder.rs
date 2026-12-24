//! 0135 QueryBuilder: a typed value, a new condition and the joining word read back in the query; the last condition stays; a list that gets shorter keeps the query and the boxes the same.

use ely_nsh_shadcn::query_builder;
use nsh_core::prelude::*;

use crate::{blanks, start};

#[component]
fn Probe() -> impl IntoElement {
    let (said, fields) = (signal(String::new()), signal(vec![SharedString::from("channel"), "level".into()]));
    view()
        .child(
            query_builder()
                .title("query")
                .fields(fields)
                .operators(vec!["is".into(), "above".into()])
                .combinators(vec!["and".into(), "or".into()])
                .add("add rule")
                .remove("remove {n}")
                .preview("reads")
                .on_change(move |q: &String| said.set(q.clone())),
        )
        .child(text("fewer").focusable(false).on_press(move || fields.set(vec!["channel".into()])).p(px(16.0)))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn builds_the_query() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:channel is", "4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:channel is 4"), "{:?}", app.screen().texts());
    app.press("add rule").unwrap();
    assert!(app.settle());
    app.press("label:or").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:channel is 4 or channel is"), "{:?}", app.screen().texts());
    app.press("label:remove 2").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:channel is 4") && app.shows("channel is 4"), "{:?}", app.screen().texts());
}

#[test]
fn the_last_condition_stays() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().enabled("label:remove 1").unwrap());
    app.press("add rule").unwrap();
    assert!(app.settle());
    assert!(app.screen().enabled("label:remove 1").unwrap());
}

#[test]
fn a_field_that_goes_gives_way_to_the_last_one() {
    let (mut app, _) = start::<Probe>();
    app.press("label:channel").unwrap();
    assert!(app.settle());
    app.press("label:level").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:level is"), "{:?}", app.screen().texts());
    app.press("text:fewer").unwrap();
    assert!(app.settle());
    assert!(app.shows("channel is") && app.shows("channel") && !app.shows("level"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(query_builder().title("query").fields(vec!["channel".into()]).operators(vec!["is".into()]).add("add rule"))
}

#[test]
fn without_joining_words_the_query_has_no_gap_and_no_line_is_blank() {
    let (mut app, _) = start::<Bare>();
    app.press("add rule").unwrap();
    assert!(app.settle());
    assert!(app.shows("channel is channel is"), "{:?}", app.screen().texts());
    assert_eq!(blanks(&app), 0, "{:?}", app.screen().texts());
}
