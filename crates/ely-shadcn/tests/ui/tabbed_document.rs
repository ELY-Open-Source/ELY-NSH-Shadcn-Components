//! 0288 TabbedDocument: tabs switch the page; closing the shown file shows its neighbor; the new key reopens it.

use ely_nsh_shadcn::tabbed_document;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            tabbed_document()
                .label("files")
                .names(vec!["a.toml".into(), "b.rs".into()])
                .bodies(vec!["alpha text".into(), "beta text".into()])
                .edited(vec![1])
                .labels(vec!["close {name}".into(), "new tab".into(), "{name} unsaved".into(), "nothing open".into()])
                .on_close(move |i: &u32| said.set(format!("close {i}"))),
        )
}

#[test]
fn tabs_switch_close_and_reopen() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("alpha text"), "{:?}", app.screen().texts());
    app.press("label:b.rs unsaved").unwrap();
    assert!(app.settle());
    assert!(app.shows("beta text"), "{:?}", app.screen().texts());
    app.press("label:close b.rs").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close 1"), "{:?}", app.screen().texts());
    assert!(app.shows("alpha text"), "{:?}", app.screen().texts());
    app.press("label:new tab").unwrap();
    assert!(app.settle());
    assert!(app.shows("beta text"), "{:?}", app.screen().texts());
}

#[test]
fn closing_every_file_shows_the_empty_words() {
    let (mut app, _) = start::<Probe>();
    app.press("label:close a.toml").unwrap();
    assert!(app.settle());
    app.press("label:b.rs unsaved").unwrap();
    assert!(app.settle());
    app.press("label:close b.rs").unwrap();
    assert!(app.settle());
    assert!(app.shows("nothing open"), "{:?}", app.screen().texts());
}
