//! 0295 LargeTitleHeader: the title and content show; the add key and the filter report.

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
                .title("PATCHBAY")
                .subtitle("rack a1")
                .placeholder("filter")
                .labels(vec!["add".into(), "settings".into()])
                .on_action(move |i: &u32| said.set(format!("action {i}")))
                .on_search(move |q: &SharedString| said.set(format!("search {q}")))
                .child(text("row body")),
        )
}

#[test]
fn keys_and_filter_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("rack a1"), "{:?}", app.screen().texts());
    assert!(app.shows("row body"), "{:?}", app.screen().texts());
    app.press("label:add").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:action 0"), "{:?}", app.screen().texts());
    app.type_text("label:filter", "ch").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:search ch"), "{:?}", app.screen().texts());
}
