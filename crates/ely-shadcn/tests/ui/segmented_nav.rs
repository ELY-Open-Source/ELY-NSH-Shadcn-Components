//! 0176 SegmentedNav: a segment reports its index and is named with its count.

use ely_nsh_shadcn::{segmented_nav};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(segmented_nav().label("filter").items(vec!["all".into(), "armed".into()]).counts(vec!["16".into(), "4".into()]).on_change(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:armed 4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}
