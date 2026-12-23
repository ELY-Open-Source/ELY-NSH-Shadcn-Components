//! 0016 SearchField: the query is reported; the clear key and Escape empty it.

use ely_nsh_shadcn::search_field;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (query, clears) = (signal(String::new()), signal(0));
    view()
        .child(
            search_field()
                .label("find")
                .clear("clear find")
                .on_change(move |t: &String| query.set(t.clone()))
                .on_clear(move || clears.update(|n| *n += 1)),
        )
        .child(text(move || format!("query:{} clears:{}", query.get(), clears.get())))
}

#[test]
fn clear_and_escape_empty_the_query() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:find", "dac").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("query:dac clears:0"));
    app.press("label:clear find").unwrap();
    assert!(app.settle());
    assert!(app.shows("query: clears:1"));
    app.type_text("label:find", "bus").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("query: clears:2"));
}
