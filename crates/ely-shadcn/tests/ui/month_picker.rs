//! 0204 MonthPicker: a month press picks it; the keys step the year; the year look pages twelve years.

use ely_nsh_shadcn::{MonthPickerVariant, month_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let names = |s: &str| s.split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view()
        .child(month_picker().label("month").value("2026-12").months(names("ja fe ma ap my jn jl au se oc no de")).controls(names("back on")).on_change(move |v: &String| said.set(v.clone())))
        .child(month_picker().label("year").value("2026").controls(names("earlier later")).variant(MonthPickerVariant::Year).on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn months_and_years_pick() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2016 – 2027"), "{:?}", app.screen().texts());
    app.press("label:on").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("2027"), "{:?}", app.screen().texts());
    app.press("label:MA").or_else(|_| app.press("label:ma")).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2027-03"), "{:?}", app.screen().texts());
    app.press("label:earlier").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2010").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2010"), "{:?}", app.screen().texts());
}
