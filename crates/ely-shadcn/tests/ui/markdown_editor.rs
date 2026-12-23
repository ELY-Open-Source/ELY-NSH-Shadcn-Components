//! 0256 MarkdownEditor: the preview key shows the rendered text; the count follows the words.

use ely_nsh_shadcn::{MarkdownEditorVariant, markdown_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(
        markdown_editor()
            .label("notes")
            .value("# Bench\nthree word line")
            .labels(vec!["edit".into(), "preview".into(), "split".into(), "{n} words".into()])
            .variant(MarkdownEditorVariant::Tabs),
    )
}

#[test]
fn the_preview_key_renders_the_text() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("4 words"), "{:?}", app.screen().texts());
    app.press("text:preview").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("Bench") && app.shows("three word line"), "{:?}", app.screen().texts());
}
