//! 0256 MarkdownEditor: a tab shows the rendered text; the count follows the words; a phone opens on the source.

use ely_nsh_shadcn::{MarkdownEditorVariant, markdown_editor};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

fn editor(variant: MarkdownEditorVariant) -> impl IntoElement {
    view().child(
        markdown_editor()
            .label("notes")
            .value("# Bench\nthree word line")
            .labels(vec!["edit".into(), "preview".into(), "split".into(), "words: {n}".into()])
            .variant(variant),
    )
}

#[component]
fn Tabbed() -> impl IntoElement {
    editor(MarkdownEditorVariant::Tabs)
}

#[component]
fn Split() -> impl IntoElement {
    editor(MarkdownEditorVariant::Split)
}

#[test]
fn the_preview_tab_renders_the_text() {
    let (mut app, _) = start::<Tabbed>();
    assert!(app.shows("words: 4"), "{:?}", app.screen().texts());
    assert!(!app.shows("split"));
    app.press("text:preview").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("Bench") && app.shows("three word line"), "{:?}", app.screen().texts());
}

#[test]
fn it_opens_on_both_and_on_a_phone_on_the_source() {
    let (mut app, _) = start::<Split>();
    assert!(!app.shows("Bench"), "{:?}", app.screen().texts());
    app.press("text:split").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("Bench"), "{:?}", app.screen().texts());
    assert!(start_desktop::<Split>().shows("Bench"));
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::markdown_editor().label("readme").value("# One")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
