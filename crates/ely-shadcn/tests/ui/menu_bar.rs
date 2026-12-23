//! 0168 MenuBar: a menu name opens its rows; choosing one reports the menu and index.

use ely_nsh_shadcn::{menu_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(menu_bar().label("bar").menus(vec!["file".into(), "edit".into()]).items(vec![vec!["new".into(), "save".into()], vec!["undo".into()]]).on_select(move |e: &ely_nsh_shadcn::MenuBarEvent| {
        let ely_nsh_shadcn::MenuBarEvent::Select(a, b) = e;
        got.set((*a * 10 + *b) as i64);
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:file").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:save").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}
