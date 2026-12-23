//! 0132 FilterBar: a chip's remove button reports its index; add and clear report; the count fills in; without filters there is nothing to clear.

use ely_nsh_shadcn::filter_bar;
use nsh_core::prelude::*;

use crate::{blank_lines, start};

#[component]
fn Probe() -> impl IntoElement {
    let (said, on) = (signal(String::new()), signal(vec![SharedString::from("rate"), "bus".into()]));
    view()
        .child(
            filter_bar()
                .label("filters")
                .filters(on)
                .add("add")
                .clear("clear")
                .remove("drop {name}")
                .count("{n} hits")
                .results(12)
                .on_remove(move |i: &u32| {
                    said.set(format!("remove {i}"));
                    on.update(|o| drop(o.remove(*i as usize)));
                })
                .on_add(move || said.set("add".into()))
                .on_clear(move || {
                    said.set("clear".into());
                    on.set(vec![]);
                }),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn reports_each_button() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:toolbar[filters]").unwrap());
    assert!(app.shows("12 hits"), "{:?}", app.screen().texts());
    app.press("label:drop bus").unwrap();
    app.wait_for("text:said:remove 1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:drop rate").unwrap() && !app.screen().matches("label:drop bus").unwrap());
    app.press("add").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:add"));
    app.press("clear").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:clear") && !app.shows("clear"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(filter_bar().label("filters").filters(vec!["rate".into()]))
}

#[test]
fn without_words_only_the_filters_show() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blank_lines(&app)), (0, 0), "{:?}", app.screen().texts());
}
