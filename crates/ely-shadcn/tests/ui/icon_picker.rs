//! 0040 IconPicker: the search narrows the cells, the empty line shows when none match, a press chooses an icon; an icon without a name is not there.

use ely_nsh_shadcn::{GLYPHS, icon_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let index = signal(0_u32);
    let names = (0..GLYPHS.len()).map(|i| SharedString::from(format!("glyph {i}"))).collect::<Vec<_>>();
    view()
        .child(icon_picker().label("icon").names(names).search("filter").empty("no icon").on_change(move |i: &u32| index.set(*i)))
        .child(text(move || format!("index:{}", index.get())))
}

#[test]
fn the_search_narrows_and_a_press_chooses() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().count("role:radio").unwrap(), GLYPHS.len());
    app.type_text("label:filter", "glyph 1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().count("role:radio").unwrap(), 11);
    app.press("label:glyph 12").unwrap();
    assert!(app.settle());
    assert!(app.shows("index:12"), "{:?}", app.screen().texts());
    app.type_text("label:filter", "x").unwrap();
    assert!(app.settle());
    assert!(app.shows("no icon"));
}

#[component]
fn Nameless() -> impl IntoElement {
    icon_picker().label("icon").empty("no icon")
}

#[test]
fn icons_without_names_are_not_there() {
    let (app, _) = start::<Nameless>();
    assert!(!app.screen().matches("role:radio").unwrap());
    assert!(app.shows("no icon"));
}

#[test]
fn a_search_without_words_is_named_by_the_picker() {
    let (app, _) = start::<Nameless>();
    let input = app.screen().layout_nodes().iter().find(|n| n.kind == nsh_core::ViewKind::Input).unwrap().id;
    let node = app.screen().accessibility(Some(&format!("view:{input}"))).unwrap().unwrap();
    assert_eq!(node.label.as_deref(), Some("icon"));
}
