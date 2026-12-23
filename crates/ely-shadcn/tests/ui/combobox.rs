//! 0029 Combobox: typing filters the list and reports the query; a row chooses its value.

use ely_nsh_shadcn::combobox;
use ely_nsh_shadcn::SelectItem;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (value, query) = (signal(String::from("none")), signal(String::new()));
    view()
        .child(
            combobox()
                .label("source")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")])
                .empty("no source")
                .on_query(move |q: &String| query.set(q.clone()))
                .on_change(move |v: &String| value.set(v.clone())),
        )
        .child(text(move || format!("value:{} query:{}", value.get(), query.get())))
}

#[test]
fn typing_filters_and_a_row_chooses() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:source", "be").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:none query:be"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:alpha").unwrap(), 0);
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b query:be"), "{:?}", app.screen().texts());
}
