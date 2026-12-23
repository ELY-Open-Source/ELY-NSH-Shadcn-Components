//! 0038 TransferList: checked rows move right with the add key; the remove-all key brings every row back.

use ely_nsh_shadcn::{TransferListWords, transfer_list};
use nsh_core::prelude::*;

use crate::start;

fn words() -> TransferListWords {
    let mut w = TransferListWords::default();
    (w.source, w.target, w.add, w.remove, w.add_all, w.remove_all) = ("in".into(), "out".into(), "add".into(), "remove".into(), "add all".into(), "remove all".into());
    (w.search, w.count, w.empty) = ("filter".into(), "{n}/{total}".into(), "none".into());
    w
}

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(transfer_list().items(vec!["mic".into(), "line".into(), "aux".into()]).words(words()).on_change(move |v: &Vec<String>| value.set(v.join(","))))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn checked_rows_move_across() {
    let (mut app, _) = start::<Probe>();
    app.press("label:aux").unwrap();
    app.press("label:mic").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("2/3"), "{:?}", app.screen().texts());
    app.press("label:add").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:mic,aux"), "{:?}", app.screen().texts());
    app.press("label:remove all").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"));
}
