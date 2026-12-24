//! 0257 CodeEditor: the copy button copies, reports and says so for a moment; the caret's place and the language stand under the code.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{CodeEditorVariant, code_editor};
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_on};

fn editor(variant: CodeEditorVariant) -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            code_editor()
                .label("source")
                .filename("clock.rs")
                .value("fn main() {}")
                .labels(vec!["line {line}, col {col}".into(), "rust".into(), "copy".into(), "copied".into()])
                .variant(variant)
                .on_copy(move || said.set("copy".into())),
        )
}

#[component]
fn Panel() -> impl IntoElement {
    editor(CodeEditorVariant::Panel)
}

#[component]
fn Bare() -> impl IntoElement {
    editor(CodeEditorVariant::Bare)
}

#[test]
fn the_copy_button_reports_copy() {
    let (mut app, _) = start_on::<Panel>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.shows("clock.rs") && app.shows("line 1, col 1") && app.shows("rust") && !app.shows("copied"), "{:?}", app.screen().texts());
    app.press("label:copy").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().clipboard(), Some("fn main() {}"));
    assert!(app.shows("said:copy") && app.shows("copied"), "{:?}", app.screen().texts());
    app.run_for(Duration::from_secs(2)).unwrap();
    assert!(!app.shows("copied"), "{:?}", app.screen().texts());
}

#[test]
fn the_bare_look_has_no_file_name() {
    let (app, _) = start::<Bare>();
    assert!(!app.shows("clock.rs") && app.shows("line 1, col 1"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::code_editor().label("code").value("fn main() {}")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
