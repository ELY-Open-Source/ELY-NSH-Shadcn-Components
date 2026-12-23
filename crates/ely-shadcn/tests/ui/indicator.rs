//! 0084 Indicator: past the most the mark shows a plus; screen readers hear the count; the mark keeps its last count while it goes.

use ely_nsh_shadcn::indicator;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(indicator().label("alerts").count(120).announce("{n} unread"))
}

#[test]
fn caps_the_mark() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("99+"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:alerts 120 unread").unwrap());
}

#[component]
fn Read() -> impl IntoElement {
    let unread = signal(5_u32);
    view().child(indicator().label("inbox").count(unread).announce("{n} unread").on_press(move || unread.set(0)))
}

#[test]
fn reading_all_takes_the_mark_away_without_showing_a_zero() {
    let (mut app, _) = start::<Read>();
    assert!(app.shows("5"), "{:?}", app.screen().texts());
    app.press("label:inbox 5 unread").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:inbox 0 unread").unwrap());
    assert!(!app.shows("0"), "{:?}", app.screen().texts());
}
