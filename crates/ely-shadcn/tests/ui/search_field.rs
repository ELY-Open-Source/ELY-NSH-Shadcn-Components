//! 0016 SearchField: the query is reported; the clear button, there only with a query, and Escape empty it; the row look does the same.

use ely_nsh_shadcn::{SearchFieldVariant, search_field};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (query, clears, focus) = (signal(String::new()), signal(0), signal(false));
    view()
        .child(
            search_field()
                .label("find")
                .clear("clear find")
                .on_change(move |t: &String| query.set(t.clone()))
                .on_clear(move || clears.update(|n| *n += 1))
                .on_focus(move |on: &bool| focus.set(*on)),
        )
        .child(text(move || format!("query:{} clears:{} focus:{}", query.get(), clears.get(), focus.get())))
}

#[test]
fn clear_and_escape_empty_the_query() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().count("label:clear find").unwrap(), 0, "an empty field has a clear button");
    app.type_text("label:find", "dac").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("query:dac clears:0 focus:true"), "{:?}", app.screen().texts());
    app.press("label:clear find").unwrap();
    assert!(app.settle());
    assert!(app.shows("query: clears:1 focus:true"), "{:?}", app.screen().texts());
    app.type_text("label:find", "bus").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("query: clears:2 focus:true"), "{:?}", app.screen().texts());
}

#[component]
fn Row() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(search_field().label("find").value("dac").clear("clear find").variant(SearchFieldVariant::Ghost).on_submit(move |t: &String| sent.set(t.clone())))
        .child(text(move || format!("sent:{}", sent.get())))
}

#[test]
fn the_row_look_submits_and_clears() {
    let (mut app, _) = start::<Row>();
    app.submit("label:find").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:dac"), "{:?}", app.screen().texts());
    app.press("label:clear find").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().input_text("label:find").unwrap(), Some(""));
}

#[component]
fn Nameless() -> impl IntoElement {
    view().child(search_field().label("find").value("dac").clear(""))
}

#[test]
fn without_a_name_there_is_no_clear_button() {
    let (app, _) = start::<Nameless>();
    assert_eq!(app.screen().count("role:button").unwrap(), 0, "{:?}", app.screen().texts());
}

#[component]
fn Off() -> impl IntoElement {
    view().child(search_field().label("find").value("dac").clear("clear find").disabled(true))
}

#[test]
fn a_disabled_field_fades_as_one() {
    let (app, _) = start::<Off>();
    let shown = app.screen().view_style("label:clear find").unwrap().unwrap().effective_opacity;
    assert_eq!(shown, ely_nsh_shadcn::tokens::opacity::DISABLED, "the clear button fades twice");
}

#[test]
fn the_search_box_is_the_field_itself() {
    let (app, seen) = start::<Probe>();
    let items = seen.lock().unwrap();
    let boxes: Vec<_> = app.screen().layout_nodes().iter().map(|n| n.id).filter(|&id| items.iter().rev().any(|item| matches!(item, nsh_core::MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role == AccessibilityRole::Search))).collect();
    assert!(boxes.iter().all(|id| items.iter().any(|item| matches!(item, nsh_core::MountItem::Create { id: of, kind: nsh_core::ViewKind::Input, .. } if of == id))), "{boxes:?}");
}
