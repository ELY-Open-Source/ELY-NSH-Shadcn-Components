//! 0204 MonthPicker: a month press picks it; the buttons turn the year; the year look turns twelve years; without a value none is picked.

use ely_nsh_shadcn::{MonthPickerVariant, month_picker};
use nsh_core::prelude::*;

use crate::start;

fn names(words: &str) -> Vec<SharedString> {
    words.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

const MONTHS: &str = "ja fe ma ap my jn jl au se oc no de";

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(month_picker().label("month").value("2026-12").months(names(MONTHS)).controls(names("back on")).on_change(move |v: &String| said.set(v.clone())))
        .child(month_picker().label("year").value("2026").controls(names("earlier later")).variant(MonthPickerVariant::Year).on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn months_and_years_pick() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2016 – 2027"), "{:?}", app.screen().texts());
    assert!(app.screen().selected("label:de").unwrap(), "the value's month is not picked");
    app.press("label:on").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("2027"), "{:?}", app.screen().texts());
    assert!(!app.screen().selected("label:de").unwrap(), "another year shows the pick");
    app.press("label:ma").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2027-03"), "{:?}", app.screen().texts());
    app.press("label:earlier").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2010").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2010"), "{:?}", app.screen().texts());
}

#[component]
fn Unset() -> impl IntoElement {
    view().child(month_picker().label("month").months(names(MONTHS))).child(month_picker().label("year").variant(MonthPickerVariant::Year))
}

#[test]
fn without_a_value_nothing_is_picked() {
    let (app, _) = start::<Unset>();
    for month in names(MONTHS) {
        assert!(!app.screen().selected(&format!("label:{month}")).unwrap(), "{month} is picked");
    }
    let years = app.screen().texts().into_iter().filter(|t| t.len() == 4 && t.parse::<u32>().is_ok()).map(str::to_string).collect::<std::collections::BTreeSet<_>>();
    let picked = years.iter().filter(|y| app.screen().count(&format!("label:{y}")).unwrap() == 1 && app.screen().selected(&format!("label:{y}")).unwrap()).count();
    assert_eq!(picked, 0, "a year is picked");
}
