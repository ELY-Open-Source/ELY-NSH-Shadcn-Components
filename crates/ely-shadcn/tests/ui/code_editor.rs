//! 0257 CodeEditor: the copy key reports Copy and stamps the copied word.

use ely_nsh_shadcn::code_editor;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            code_editor()
                .label("source")
                .filename("clock.rs")
                .value("fn main() {}")
                .labels(vec!["LN {line}, COL {col}".into(), "RUST".into(), "copy".into(), "copied".into()])
                .on_copy(move || said.set("copy".into())),
        )
}

#[test]
fn the_copy_key_reports_copy() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("CLOCK.RS") && app.shows("LN 1, COL 1"), "{:?}", app.screen().texts());
    app.press("label:copy").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:copy") && app.shows("COPIED"), "{:?} {:?}", app.screen().texts(), app.screen().clipboard());
}
