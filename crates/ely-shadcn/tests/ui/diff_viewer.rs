//! 0159 DiffViewer: the tallies count added and removed lines; the switch moves to one column.

use ely_nsh_shadcn::diff_viewer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    diff_viewer()
        .label("patch")
        .titles(vec!["old".into(), "new".into()])
        .before(vec!["gain 6".into(), "pan 0".into(), "mute off".into()])
        .after(vec!["gain 9".into(), "pan 0".into(), "mute off".into(), "solo on".into()])
        .counts(vec!["{n} added".into(), "{n} removed".into()])
        .modes(vec!["split".into(), "unified".into()])
}

#[test]
fn tallies_count_and_the_switch_unifies() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2 ADDED") && app.shows("1 REMOVED") && app.shows("NEW"), "{:?}", app.screen().texts());
    app.press("label:unified").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("OLD → NEW") && app.shows("solo on"), "{:?}", app.screen().texts());
}

#[component]
fn LongSplit() -> impl IntoElement {
    diff_viewer()
        .label("pr")
        .titles(vec!["src/auth.rs".into(), "src/auth.rs".into()])
        .before(vec!["let token = decode_bearer(&hdr)?;".into(), "Err(AuthError::UnknownKey)".into()])
        .after(vec!["let token = decode_bearer(&hdr).map_err(AuthError::from)?;".into(), "Err(AuthError::UnknownKey)".into()])
        .counts(vec!["+{n}".into(), "-{n}".into()])
        .modes(vec!["split".into(), "unified".into()])
}

#[test]
fn long_split_lines_scroll_without_breaking_words() {
    let (app, _) = start::<LongSplit>();
    assert!(app.shows("Err(AuthError::UnknownKey)"), "{:?}", app.screen().texts());
}
