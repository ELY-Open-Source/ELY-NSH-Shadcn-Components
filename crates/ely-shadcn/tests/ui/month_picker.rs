//! 0204 MonthPicker: a month press picks it; the buttons turn the year; the year look turns twelve years; without a value none is picked.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{MonthPickerVariant, month_picker};
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_on};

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

#[component]
fn Edges() -> impl IntoElement {
    view()
        .child(month_picker().label("month").value("9999-12").months(names("ja fe")).controls(names("back on")))
        .child(month_picker().label("year").value("9999").controls(names("earlier later")).variant(MonthPickerVariant::Year))
}

#[test]
fn the_years_end_where_a_date_does_and_months_without_names_are_not_there() {
    let (mut app, _) = start::<Edges>();
    assert!(app.press("label:on").is_err() && app.press("label:later").is_err(), "a button past the last year takes a press");
    assert!(app.shows("9996 – 9999") && !app.shows("10000"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:button").unwrap(), 4 + 2 + 4, "{:?}", app.screen().texts());
}

#[test]
fn this_month_moves_on_at_midnight() {
    let late = chrono::NaiveDate::from_ymd_opt(2026, 1, 31).unwrap().and_hms_opt(23, 59, 0).unwrap().and_local_timezone(chrono::Local).unwrap();
    let (mut app, _) = start_on::<Unset>(Clock::manual(SystemTime::from(late)));
    let ground = |app: &nsh_testing::Headless, month: &str| app.screen().view_style(&format!("label:{month}")).unwrap().unwrap().background_color;
    assert_ne!(ground(&app, "ja"), ground(&app, "ma"));
    app.run_for(Duration::from_secs(120)).unwrap();
    assert!(app.settle());
    assert_eq!(ground(&app, "ja"), ground(&app, "ma"), "last month is still marked");
    assert_ne!(ground(&app, "fe"), ground(&app, "ma"));
}
