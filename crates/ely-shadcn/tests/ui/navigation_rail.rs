//! 0173 NavigationRail: a destination reports its index; the main action reports itself; the top button widens the rail.

use ely_nsh_shadcn::navigation_rail;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(navigation_rail().label("rail").items(vec!["mix".into(), "patch".into()]).action("rec").menu("wide").on_change(move |i: &u32| got.set(*i as i64)).on_action(move || got.set(9))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:patch").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
    app.press("label:rec").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:9"), "{:?}", app.screen().texts());
}

#[test]
fn widened_it_names_the_action_and_keeps_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:patch").unwrap();
    assert!(app.settle());
    assert!(!app.shows("rec"), "narrow, the action is an icon: {:?}", app.screen().texts());
    app.press("label:wide").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().accessibility_state("label:wide").unwrap().expanded, Some(true));
    assert!(app.shows("rec") && app.screen().accessibility_state("label:patch").unwrap().current.is_some(), "{:?}", app.screen().texts());
}

#[component]
fn Plain() -> impl IntoElement {
    navigation_rail().label("rail").items(vec!["mix".into()]).menu("wide")
}

#[test]
fn without_an_action_it_has_no_button_for_one() {
    let (app, _) = start::<Plain>();
    assert_eq!(app.screen().count("role:button"), Ok(1));
}

#[component]
fn Fixed() -> impl IntoElement {
    navigation_rail().label("rail").items(vec!["mix".into()])
}

#[test]
fn without_a_name_the_button_that_widens_it_is_not_there() {
    let (app, _) = start::<Fixed>();
    assert_eq!(app.screen().count("role:button"), Ok(0));
}
