//! 0135 QueryBuilder: a typed value, a new rule and the join read back in the query.

use ely_nsh_shadcn::query_builder;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            query_builder()
                .title("query")
                .fields(vec!["channel".into(), "level".into()])
                .operators(vec!["is".into(), "above".into()])
                .combinators(vec!["and".into(), "or".into()])
                .add("add rule")
                .remove("remove {n}")
                .preview("reads")
                .on_change(move |q: &String| said.set(q.clone())),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn builds_the_query() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:channel is", "4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:channel is 4"), "{:?}", app.screen().texts());
    app.press("ADD RULE").unwrap();
    assert!(app.settle());
    app.press("label:or").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:channel is 4 or channel is"), "{:?}", app.screen().texts());
    app.press("label:remove 2").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:channel is 4"), "{:?}", app.screen().texts());
}
