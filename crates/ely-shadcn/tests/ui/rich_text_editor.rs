//! 0255 RichTextEditor: a format button presses and holds its state; Markdown and plain lines become blocks; the count reads the words.

use ely_nsh_shadcn::rich_text_editor;
use nsh_core::{Checked, prelude::*};

use crate::start;

const NAMES: [&str; 10] = ["bold", "italic", "underline", "strike", "heading 1", "heading 2", "list", "quote", "link", "code"];

fn editor(value: &'static str) -> impl IntoElement {
    view().child(rich_text_editor().label("log").value(value).names(NAMES.map(SharedString::from).to_vec()).count("words: {n}"))
}

#[component]
fn Plain() -> impl IntoElement {
    editor("check the bench")
}

#[test]
fn a_format_button_holds_its_state() {
    let (mut app, _) = start::<Plain>();
    assert!(app.shows("words: 3"), "{:?}", app.screen().texts());
    for name in ["bold", "heading 2"] {
        assert_eq!(app.screen().accessibility_state(&format!("label:{name}")).unwrap().pressed, Some(Checked::False));
        app.press(&format!("label:{name}")).unwrap();
        assert!(app.settle(), "the app never settled");
        assert_eq!(app.screen().accessibility_state(&format!("label:{name}")).unwrap().pressed, Some(Checked::True), "{name}");
    }
    assert_eq!(app.screen().accessibility_state("label:heading 1").unwrap().pressed, Some(Checked::False));
}

#[component]
fn Blocks() -> impl IntoElement {
    editor("## Title\nplain 2 * 3 * 4\n#123 stays\n\n- one\n- two\n> **quoted**")
}

#[test]
fn a_line_is_a_paragraph_unless_it_is_markdown() {
    let (app, _) = start::<Blocks>();
    for shown in ["Title", "plain 2 * 3 * 4", "#123 stays", "one", "two", "quoted"] {
        assert!(app.shows(shown), "{shown}: {:?}", app.screen().texts());
    }
    assert_eq!(app.screen().texts().iter().filter(|t| **t == "•").count(), 2, "{:?}", app.screen().texts());
}

#[component]
fn Empty() -> impl IntoElement {
    view().child(rich_text_editor().label("log").placeholder("write"))
}

#[test]
fn an_empty_page_shows_its_placeholder_and_no_count() {
    let (app, _) = start::<Empty>();
    let shown: Vec<&str> = app.screen().texts().iter().map(|t| t.trim_start_matches(char::is_control).trim_start_matches('\u{200b}')).filter(|t| !t.is_empty()).collect();
    assert_eq!(shown, ["log", "write"]);
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::rich_text_editor().label("notes")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
