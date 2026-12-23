//! 0258 MentionInput: @ lists the people who match, the keys and presses choose one, and the name goes in the text.

use ely_nsh_shadcn::{MentionInputVariant, mention_input};
use nsh_core::prelude::*;

use crate::start;

fn field(variant: MentionInputVariant) -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            mention_input()
                .label("message")
                .people(vec!["Ada Byron".into(), "Max Planck".into(), "Emma Noether".into()])
                .roles(vec!["Bench".into(), "Mix".into(), "Math".into()])
                .labels(vec!["no one".into(), "type @".into()])
                .variant(variant)
                .on_mention(move |i: &u32| said.update(|s| *s += &format!(" mention {i}")))
                .on_change(move |t: &String| said.set(t.clone()))
                .on_submit(move |t: &String| said.set(format!("submit {t}"))),
        )
}

#[component]
fn Probe() -> impl IntoElement {
    field(MentionInputVariant::Field)
}

#[component]
fn Composer() -> impl IntoElement {
    field(MentionInputVariant::Composer)
}

#[test]
fn a_mention_reports_and_fills_the_name() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("type @"));
    app.type_text("label:message", "ping @ma").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("Ada Byron") && app.shows("Max Planck"), "{:?}", app.screen().texts());
    app.press("label:Max Planck").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:ping @Max Planck  mention 1"), "{:?}", app.screen().texts());
    assert!(app.shows("Max Planck") && !app.shows("type @"), "{:?}", app.screen().texts());
}

#[test]
fn no_match_says_so() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:message", "@zz").unwrap();
    assert!(app.settle());
    assert!(app.shows("no one"), "{:?}", app.screen().texts());
}

#[test]
fn the_keys_choose_after_an_emoji() {
    let (mut app, _) = start::<Composer>();
    app.type_text("label:message", "\u{1F680} @").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:\u{1F680} @Max Planck  mention 1"), "{:?}", app.screen().texts());
}

#[test]
fn escape_closes_the_list_and_return_then_submits() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:message", "at @").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("Ada Byron"));
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(!app.shows("Ada Byron"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:submit at @"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::mention_input().label("comment").value("hi @").people(vec!["".into(), "Mira".into()])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
