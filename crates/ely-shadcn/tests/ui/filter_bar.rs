//! 0132 FilterBar: a tag's remove key reports its index; add and clear report; the count fills in.

use ely_nsh_shadcn::filter_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            filter_bar()
                .label("filters")
                .filters(vec!["rate".into(), "bus".into()])
                .add("add")
                .clear("clear")
                .remove("drop {name}")
                .count("{n} hits")
                .results(12)
                .on_remove(move |i: &u32| said.set(format!("remove {i}")))
                .on_add(move || said.set("add".into()))
                .on_clear(move || said.set("clear".into())),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn reports_each_key() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:toolbar[filters]").unwrap());
    assert!(app.shows("12 hits"), "{:?}", app.screen().texts());
    app.press("label:drop bus").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:remove 1"), "{:?}", app.screen().texts());
    app.press("add").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:add"));
    app.press("clear").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:clear"));
}
