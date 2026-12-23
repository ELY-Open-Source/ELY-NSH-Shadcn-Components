//! 0177 TableOfContents: a heading reports its index; the current one is named so.

use ely_nsh_shadcn::{table_of_contents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(table_of_contents().title("contents").headings(vec!["overview".into(), "signal path".into()]).levels(vec![0, 1]).label("{heading}, current").on_jump(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:overview, current").unwrap(), "{:?}", app.screen().texts());
    app.press("label:signal path").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}
