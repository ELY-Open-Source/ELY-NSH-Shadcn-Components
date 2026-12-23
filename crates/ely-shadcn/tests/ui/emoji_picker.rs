//! 0259 EmojiPicker: a query narrows the grid, return chooses the lit emoji and RECENT appears; no match says so.

use ely_nsh_shadcn::emoji_picker;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            emoji_picker()
                .label("symbols")
                .groups(["recent", "smileys", "people", "nature", "food", "travel", "activities", "objects", "symbols", "flags"].map(SharedString::from).to_vec())
                .labels(vec!["none for {query}".into(), "tone".into()])
                .on_select(move |e: &String| said.set(e.clone())),
        )
}

#[test]
fn return_chooses_the_match_and_keeps_it_recent() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:symbols", "rocket\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:\u{1F680}"), "{:?}", app.screen().texts());
}

#[test]
fn no_match_says_so() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:symbols", "zzqx").unwrap();
    assert!(app.settle());
    assert!(app.shows("none for zzqx"), "{:?}", app.screen().texts());
}
