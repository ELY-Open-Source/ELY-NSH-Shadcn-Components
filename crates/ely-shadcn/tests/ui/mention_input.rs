//! 0258 MentionInput: an at sign lists the people who match; pressing one reports it and puts the name in the text.

use ely_nsh_shadcn::mention_input;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            mention_input()
                .label("message")
                .people(vec!["Ada Byron".into(), "Max Planck".into()])
                .roles(vec!["Bench".into(), "Mix".into()])
                .labels(vec!["no one".into(), "type @".into()])
                .on_mention(move |i: &u32| said.update(|s| *s += &format!(" mention {i}")))
                .on_change(move |t: &String| said.set(t.clone())),
        )
}

#[test]
fn a_mention_reports_and_fills_the_name() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:message", "ping @ma").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("Ada Byron"), "{:?}", app.screen().texts());
    app.press("label:Max Planck").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:ping @Max Planck  mention 1"), "{:?}", app.screen().texts());
}

#[test]
fn no_match_says_so() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:message", "@zz").unwrap();
    assert!(app.settle());
    assert!(app.shows("no one"), "{:?}", app.screen().texts());
}
