//! 0288 TabbedDocument: tabs switch the page; closing the shown file shows its neighbor; the new key reopens it.

use ely_nsh_shadcn::{tabbed_document, tokens::space};
use nsh_core::{Size, prelude::*};

use crate::{start, start_desktop};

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

#[component]
fn Growing() -> impl IntoElement {
    let names = signal(vec![SharedString::from("a.toml"), "b.rs".into()]);
    view()
        .child(ely_nsh_shadcn::button().label("add").on_press(move || names.update(|n| n.push("c.md".into()))))
        .child(ely_nsh_shadcn::button().label("cut").on_press(move || names.set(vec!["a.toml".into()])))
        .child(tabbed_document().label("files").names(names).bodies(vec!["alpha text".into(), "beta text".into(), "gamma text".into()]).labels(vec!["close {name}".into()]))
}

#[component]
fn Unsaved() -> impl IntoElement {
    tabbed_document().label("files").names(vec!["a.toml".into()]).edited(vec![0])
}

#[test]
fn an_unsaved_tab_without_a_close_button_has_one_dot() {
    let (app, _) = start::<Unsaved>();
    let dot = Size::new(space::S2, space::S2);
    assert_eq!(app.screen().layout_nodes().iter().filter(|n| !n.hidden && n.bounds.size == dot).count(), 1);
}

#[test]
fn files_that_come_open_a_tab_and_the_shown_one_that_goes_gives_way() {
    let (mut app, _) = start::<Growing>();
    app.press("add").unwrap();
    app.press("label:c.md").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("gamma text"), "{:?}", app.screen().texts());
    app.press("cut").unwrap();
    assert!(app.settle());
    assert!(app.shows("alpha text") && !app.shows("c.md") && !app.shows("b.rs"), "{:?}", app.screen().texts());
}

#[test]
fn the_arrow_keys_move_between_the_tabs() {
    let (mut app, _) = start::<Growing>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    for key in ["tab", "tab", "tab", "right"] {
        app.press_key(key).unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("beta text"), "{:?}", app.screen().texts());
}

#[test]
fn the_shown_file_closes_from_the_keyboard_also_while_unsaved() {
    let mut app = start_desktop::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    for key in ["tab", "right"] {
        app.press_key(key).unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("beta text"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:close b.rs").unwrap(), "only a pointer brings up the close button");
    for key in ["tab", "space"] {
        app.press_key(key).unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("said:close 1"), "{:?}", app.screen().texts());
}
