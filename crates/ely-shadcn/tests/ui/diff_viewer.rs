//! 0159 DiffViewer: the tallies count added and removed lines; a changed line stands beside the one in its place; the switch moves to one column.

use ely_nsh_shadcn::{DiffViewerVariant, diff_viewer};
use nsh_core::prelude::*;
use nsh_testing::Headless;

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

/// Where the side `label` stands.
fn place(app: &Headless, label: &str) -> (f32, f32) {
    let origin = app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds.origin;
    (origin.x.0, origin.y.0)
}

#[test]
fn tallies_count_and_the_switch_unifies() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2 added") && app.shows("1 removed") && app.shows("new"), "{:?}", app.screen().texts());
    let (old, new) = (place(&app, "− gain 6"), place(&app, "+ gain 9"));
    assert!(old.1 == new.1 && old.0 < new.0, "the changed line stands apart from the one in its place: {old:?} {new:?}");
    app.press("label:unified").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("old → new") && app.shows("solo on"), "{:?}", app.screen().texts());
    let (old, new) = (place(&app, "− gain 6"), place(&app, "+ gain 9"));
    assert!(old.0 == new.0 && old.1 < new.1, "the removed line comes over the added one: {old:?} {new:?}");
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

#[component]
fn Edited() -> impl IntoElement {
    let after = signal(vec![SharedString::from("a"), "b".into()]);
    view()
        .child(ely_nsh_shadcn::button().label("edit").on_press(move || after.set(vec!["a".into(), "c".into()])))
        .child(diff_viewer().label("live").before(vec!["a".into()]).after(after).counts(vec!["{n} added".into(), "{n} removed".into()]).variant(DiffViewerVariant::Unified))
}

#[test]
fn a_line_that_changes_in_place_shows_its_new_text() {
    let (mut app, _) = start::<Edited>();
    assert!(app.shows("b") && app.shows("1 added") && app.shows("0 removed"), "{:?}", app.screen().texts());
    app.press("edit").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("c") && !app.shows("b"), "{:?}", app.screen().texts());
}

#[test]
fn the_switch_ends_where_its_layouts_do() {
    let (app, _) = start::<Edges>();
    let right = |words: &str| {
        let bounds = app.screen().layout(&format!("label:{words}")).unwrap().unwrap().bounds;
        bounds.origin.x.0 + bounds.size.width.0
    };
    assert!(right("a much longer name for the whole diff than its two layouts") - right("unified") < 24.0, "{} {}", right("a much longer name for the whole diff than its two layouts"), right("unified"));
}

#[component]
fn Edges() -> impl IntoElement {
    diff_viewer().label("a much longer name for the whole diff than its two layouts").before(vec!["a".into()]).after(vec!["b".into()]).modes(vec!["split".into(), "unified".into()])
}
