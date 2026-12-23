//! 0259 EmojiPicker: a query narrows the grid, return chooses the highlighted emoji and keeps it as a recent one; no match says so.

use ely_nsh_shadcn::{EmojiPickerVariant, emoji_picker};
use nsh_core::prelude::*;

use crate::start;

const GROUPS: [&str; 10] = ["recent", "smileys", "people", "nature", "food", "travel", "activities", "objects", "symbols", "flags"];

fn picker(variant: EmojiPickerVariant) -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            emoji_picker()
                .label("emoji")
                .groups(GROUPS.map(SharedString::from).to_vec())
                .labels(vec!["none for {query}".into(), "tone".into(), "pick one".into()])
                .variant(variant)
                .on_select(move |e: &String| said.set(e.clone())),
        )
}

#[component]
fn Panel() -> impl IntoElement {
    picker(EmojiPickerVariant::Panel)
}

#[component]
fn Compact() -> impl IntoElement {
    picker(EmojiPickerVariant::Compact)
}

#[test]
fn return_chooses_the_match_and_keeps_it_recent() {
    let (mut app, _) = start::<Panel>();
    assert!(app.shows("pick one") && !app.screen().matches("label:recent").unwrap(), "{:?}", app.screen().texts());
    app.type_text("label:emoji", "rocket").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("Rocket"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:\u{1F680}") && app.screen().matches("label:recent").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn the_tone_button_goes_through_the_skin_tones() {
    let (mut app, _) = start::<Compact>();
    app.press("label:tone").unwrap();
    app.type_text("label:emoji", "thumbs up\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:\u{1F44D}\u{1F3FB}"), "{:?}", app.screen().texts());
}

#[test]
fn no_match_says_so() {
    let (mut app, _) = start::<Compact>();
    assert!(!app.shows("pick one") && !app.screen().matches("label:smileys").unwrap());
    app.type_text("label:emoji", "zzqx").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("none for zzqx"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::emoji_picker().label("emoji")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
