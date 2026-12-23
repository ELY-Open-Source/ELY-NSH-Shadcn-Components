//! 0295 LargeTitleHeader: the title and content show; the buttons and the search field report; without a placeholder there is no field.

use ely_nsh_shadcn::large_title_header;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .h(px(600.0))
        .child(text(move || format!("said:{}", said.get())))
        .child(
            large_title_header()
                .title("patchbay")
                .subtitle("rack a1")
                .placeholder("filter")
                .labels(vec!["add".into(), "settings".into(), "clear".into()])
                .on_action(move |i: &u32| said.set(format!("action {i}")))
                .on_search(move |q: &SharedString| said.set(format!("search {q}")))
                .child(text("row body")),
        )
}

#[test]
fn buttons_and_search_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("role:header[patchbay]").unwrap());
    assert!(app.shows("rack a1") && app.shows("row body"), "{:?}", app.screen().texts());
    app.press("label:add").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:action 0"), "{:?}", app.screen().texts());
    app.press("label:settings").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:action 1"), "{:?}", app.screen().texts());
    app.type_text("label:filter", "ch").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:search ch"), "{:?}", app.screen().texts());
    app.press("label:clear").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:search"), "{:?}", app.screen().texts());
}

#[component]
fn Plain() -> impl IntoElement {
    view().h(px(600.0)).child(large_title_header().title("a title far too long to stand between two buttons").labels(vec!["add".into(), "settings".into()]).child(text("row body")))
}

#[test]
fn a_long_title_stays_clear_of_the_buttons() {
    let (app, _) = start::<Plain>();
    assert!(!app.screen().matches("role:search").unwrap());
    let small = app.screen().layout_nodes().into_iter().filter(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with("a title"))).map(|n| n.bounds).min_by(|a, b| a.size.width.0.total_cmp(&b.size.width.0)).unwrap();
    let add = app.screen().layout("label:add").unwrap().unwrap().bounds;
    assert!(small.origin.x + small.size.width <= add.origin.x, "{small:?} {add:?}");
}
