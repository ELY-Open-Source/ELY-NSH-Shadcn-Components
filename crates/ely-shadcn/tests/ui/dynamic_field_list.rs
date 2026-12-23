//! 0137 DynamicFieldList: fields move and report the order; the list stops at its limit and says so, or has none.

use ely_nsh_shadcn::dynamic_field_list;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            dynamic_field_list()
                .title("sends")
                .item_label("send {n}")
                .items(vec!["cue".into(), "verb".into()])
                .max(3)
                .add("add")
                .limit("full")
                .actions(vec!["remove {name}".into(), "up {name}".into(), "down {name}".into()])
                .on_change(move |v: &Vec<String>| said.set(v.join(","))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn moves_and_fills() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2/3"));
    assert!(!app.screen().enabled("label:up cue").unwrap() && !app.screen().enabled("label:down verb").unwrap());
    app.press("label:down cue").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:verb,cue"), "{:?}", app.screen().texts());
    assert!(!app.shows("full"));
    app.press("add").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:verb,cue,") && app.shows("full") && app.shows("3/3"), "{:?}", app.screen().texts());
    app.press("label:remove verb").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:cue,"), "{:?}", app.screen().texts());
}

#[component]
fn Endless() -> impl IntoElement {
    let items = signal(Vec::<SharedString>::new());
    view()
        .child(dynamic_field_list().title("sends").item_label("send {n}").items(items).add("add").limit("full").on_change(move |v: &Vec<String>| items.set(v.iter().map(|v| v.clone().into()).collect())))
        .child(text(move || format!("said:{}", items.with(|i| i.join(",")))))
}

#[test]
fn without_a_limit_it_never_fills() {
    let (mut app, _) = start::<Endless>();
    for n in 1..=3 {
        app.press("add").unwrap();
        assert!(app.settle());
        app.type_text(&format!("label:send {n}"), &n.to_string()).unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("said:1,2,3") && !app.shows("full"), "{:?}", app.screen().texts());
}
