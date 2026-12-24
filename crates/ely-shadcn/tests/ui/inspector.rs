//! 0289 Inspector: a committed field reports its value; a section folds; no fields shows the empty words.

use ely_nsh_shadcn::inspector;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            inspector()
                .label("inspector")
                .sections(vec!["preamp".into(), "clock".into()])
                .counts(vec![2, 1])
                .fields(vec!["gain".into(), "pad".into(), "source".into()])
                .values(vec!["+24".into(), "-20".into(), "adat".into()])
                .on_change(move |e: &ely_nsh_shadcn::InspectorEvent| {
                    let ely_nsh_shadcn::InspectorEvent::Change(i, v) = e;
                    said.set(format!("change {i} {v}"));
                }),
        )
        .child(inspector().label("idle").empty("nothing selected"))
}

#[test]
fn commits_folds_and_shows_empty() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("nothing selected"), "{:?}", app.screen().texts());
    app.type_text("label:gain", "0\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 +240"), "{:?}", app.screen().texts());
    assert!(app.shows("source"), "{:?}", app.screen().texts());
    app.press("label:clock").unwrap();
    assert!(app.settle());
    assert!(!app.shows("source"), "{:?}", app.screen().texts());
}

#[component]
fn Overcounted() -> impl IntoElement {
    inspector().label("odd").sections(vec!["one".into(), "two".into(), "three".into()]).counts(vec![1, u32::MAX, u32::MAX]).fields(vec!["a".into(), "b".into()])
}

#[test]
fn counts_past_the_fields_take_those_there_are() {
    let (app, _) = start::<Overcounted>();
    assert!(app.shows("a") && app.shows("b") && app.shows("three"), "{:?}", app.screen().texts());
}
