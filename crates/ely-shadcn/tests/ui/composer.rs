//! 0271 Composer: the send key sends the trimmed text and empties the field; past the limit it refuses.

use ely_nsh_shadcn::composer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(composer().label("note").labels(vec!["send".into(), "attach".into(), "emoji".into(), "{n}/{max}".into(), "go".into()]).max(8u32).on_send(move |m: &String| said.set(m.clone())))
}

#[test]
fn send_reports_the_text_and_empties_the_field() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:note", " hello ").unwrap();
    assert!(app.settle());
    assert!(app.shows("7/8"), "{:?}", app.screen().texts());
    app.press("label:send").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:hello"), "{:?}", app.screen().texts());
    assert!(app.shows("0/8"), "{:?}", app.screen().texts());
}

#[test]
fn over_the_limit_nothing_is_sent() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:note", "far too long").unwrap();
    assert!(app.settle());
    assert!(!app.screen().enabled("label:send").unwrap());
    assert!(app.shows("12/8"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(composer().label("limited").labels(vec!["send".into()]).max(8u32)).child(composer().label("free").labels(vec!["send".into()]))
}

#[test]
fn a_count_without_its_words_leaves_no_gap() {
    let (app, _) = start::<Wordless>();
    let width = |label: &str| app.screen().layout(label).unwrap().unwrap().bounds.size.width;
    assert_eq!(width("label:limited"), width("label:free"));
}
