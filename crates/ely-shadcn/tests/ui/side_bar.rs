//! 0164 SideBar: a press on a row reports it, open or folded; a destination without a group is not lost.

use ely_nsh_shadcn::side_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(side_bar().label("side").sections(vec!["signal".into(), "system".into()]).items(vec!["mixer".into(), "clock".into(), "presets".into(), "help".into()]).members(vec![0, 0, 1]).footer("all well").on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:presets").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}

#[test]
fn a_destination_without_a_group_shows() {
    let (mut app, _) = start::<Probe>();
    app.press("label:help").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:3"), "{:?}", app.screen().texts());
}

#[test]
fn folded_it_keeps_every_destination_by_name() {
    let (mut app, _) = start::<Probe>();
    let fold = "role:button[side]";
    assert_eq!(app.screen().accessibility_state(fold).unwrap().expanded, Some(true));
    app.press(fold).unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().accessibility_state(fold).unwrap().expanded, Some(false));
    assert!(app.shows("mi") && !app.shows("mixer") && !app.shows("signal") && !app.shows("all well"), "{:?}", app.screen().texts());
    app.press("label:clock").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
    app.press(fold).unwrap();
    assert!(app.settle());
    assert!(app.shows("mixer") && app.screen().accessibility_state("label:clock").unwrap().current.is_some(), "{:?}", app.screen().texts());
}
