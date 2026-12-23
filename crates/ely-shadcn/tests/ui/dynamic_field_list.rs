//! 0137 DynamicFieldList: slots move and report the order; the list stops at its limit and says so.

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
    app.press("label:down cue").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:verb,cue"), "{:?}", app.screen().texts());
    assert!(!app.shows("full"));
    app.press("ADD").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:verb,cue,") && app.shows("full"), "{:?}", app.screen().texts());
    app.press("label:remove verb").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:cue,"), "{:?}", app.screen().texts());
}
