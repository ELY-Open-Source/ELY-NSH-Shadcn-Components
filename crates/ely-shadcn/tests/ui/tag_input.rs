//! 0025 TagInput: Return and leaving the field add what is typed, once; a chip's button and Backspace take tags out, the button leaving the keys in the field, Escape drops the draft.

use ely_nsh_shadcn::tag_input;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .child(
            tag_input()
                .label("tags")
                .tags(vec![SharedString::from("ANALOG"), SharedString::from("STEREO")])
                .placeholder("add tag")
                .remove("remove {tag}")
                .on_add(move |t: &String| log.update(|l| l.push_str(&format!("+{t}"))))
                .on_remove(move |i: &u32| log.update(|l| l.push_str(&format!("-{i}")))),
        )
        .child(text(move || format!("log:{}", log.get())))
}

#[test]
fn tags_are_added_and_removed() {
    let (mut app, _) = start::<Probe>();
    app.press("label:remove ANALOG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("log:-0"));
    app.type_text("label:tags", "LOCKED\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("log:-0+LOCKED"), "{:?}", app.screen().texts());
    assert!(app.shows("LOCKED"));
}

#[test]
fn a_tag_there_is_not_added_again() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:tags", "stereo\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("log:"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().input_text("label:tags").unwrap(), Some(""));
}

#[test]
fn backspace_takes_the_last_tag_and_escape_drops_the_draft() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:tags", "LOC").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().input_text("label:tags").unwrap(), Some(""));
    app.press_key("backspace").unwrap();
    assert!(app.settle());
    assert!(app.shows("log:-1") && !app.shows("STEREO"), "{:?}", app.screen().texts());
}

#[test]
fn a_chip_taken_out_by_its_button_leaves_the_keys_in_the_field() {
    let mut app = start_desktop::<Probe>();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("log:-0"), "{:?}", app.screen().texts());
    app.press_key("backspace").unwrap();
    assert!(app.settle());
    assert!(app.shows("log:-0-0") && !app.shows("STEREO"), "{:?}", app.screen().texts());
}

#[component]
fn Nameless() -> impl IntoElement {
    view().child(tag_input().label("tags").tags(vec!["ANALOG".into()]).remove(""))
}

#[test]
fn without_a_name_a_chip_has_no_button() {
    let (app, _) = start::<Nameless>();
    assert_eq!(app.screen().count("role:button").unwrap(), 0, "{:?}", app.screen().texts());
}
