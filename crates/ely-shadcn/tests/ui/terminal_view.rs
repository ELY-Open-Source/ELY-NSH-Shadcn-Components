//! 0268 TerminalView: the clear key reports Clear; a closed link says so.

use ely_nsh_shadcn::terminal_view;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            terminal_view()
                .label("bench shell")
                .prompt("$ ")
                .lines(vec!["boot ok".into()])
                .labels(vec!["clear".into(), "copy".into(), "linked".into(), "unlinked".into()])
                .on_clear(move || said.set("clear".into())),
        )
}

#[test]
fn the_clear_key_reports_clear() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("unlinked"), "{:?}", app.screen().texts());
    app.press("label:clear").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:clear"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::terminal_view().label("shell")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}

#[component]
fn Typed() -> impl IntoElement {
    ely_nsh_shadcn::terminal_view().label("shell").prompt("$ ").connected(true)
}

#[test]
fn a_wide_character_is_rubbed_out_whole() {
    let (mut app, _) = start::<Typed>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.type_text("label:shell", "a世").unwrap();
    app.press_key("backspace").unwrap();
    app.type_text("label:shell", "b").unwrap();
    assert!(app.settle());
    assert!(app.screen().texts().iter().any(|t| t.trim_end().ends_with("$ ab")), "{:?}", app.screen().texts());
}

#[component]
fn Headless() -> impl IntoElement {
    ely_nsh_shadcn::terminal_view().label("shell").prompt("$ ").connected(true).labels(vec!["clear".into(), "copy".into(), "linked".into(), "unlinked".into()]).variant(ely_nsh_shadcn::TerminalViewVariant::Bare)
}

#[test]
fn the_buttons_of_the_bare_look_cover_no_output() {
    let (app, _) = start::<Headless>();
    let nodes = app.screen().layout_nodes();
    let button = nodes.iter().find(|n| n.id == app.screen().id("label:clear").unwrap()).unwrap().bounds;
    let console = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with('$'))).unwrap().bounds;
    assert!(button.origin.y + button.size.height <= console.origin.y, "button {button:?} over console {console:?}");
}

#[component]
fn Wide() -> impl IntoElement {
    ely_nsh_shadcn::terminal_view().label("shell").prompt("$ ").connected(true).lines(vec!["ok ".repeat(30).into(), "done".into()])
}

#[test]
fn no_word_is_lost_at_any_width() {
    let (mut app, _) = crate::start_wide::<Wide>(px(1200.0));
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.type_text("label:shell", &"ab ".repeat(30)).unwrap();
    for wide in [1200.0, 700.0, 320.0, 500.0, 320.0, 1200.0] {
        app.set_viewport(nsh_core::Size::new(px(wide), px(844.0))).unwrap();
        app.wait(std::time::Duration::from_millis(400)).unwrap();
        assert!(app.settle());
        let all: String = app.screen().texts().concat().split_whitespace().collect();
        assert_eq!((all.matches("ok").count(), all.matches("done").count(), all.matches('$').count(), all.matches("ab").count()), (30, 1, 1, 30), "{wide} pt: {:?}", app.screen().texts());
    }
}
