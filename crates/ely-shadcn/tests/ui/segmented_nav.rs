//! 0176 SegmentedNav: a segment reports its index and is named with its count; more than fit scroll whole.

use ely_nsh_shadcn::segmented_nav;
use nsh_core::{AccessibilityCurrent, prelude::*};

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
    assert_eq!(app.screen().accessibility_state("label:armed 4").unwrap().current, Some(AccessibilityCurrent::Page));
    assert_eq!(app.screen().accessibility_state("label:all 16").unwrap().current, None);
}

#[component]
fn Long() -> impl IntoElement {
    view()
        .child(segmented_nav().label("long").items(["everything", "production", "development", "archived", "suspended"].map(SharedString::from).to_vec()).counts(vec!["1200".into()]).current(9))
        .child(segmented_nav().label("none"))
}

#[test]
fn names_that_do_not_fit_stay_whole_and_a_missing_count_is_left_out() {
    let (app, _) = start::<Long>();
    assert!(app.screen().matches("label:everything 1200").unwrap() && app.screen().matches("label:suspended").unwrap());
}
