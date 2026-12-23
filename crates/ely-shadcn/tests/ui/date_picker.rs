//! 0200 DatePicker: the box opens the month; a day sets the value; a range takes two days.

use ely_nsh_shadcn::{DatePickerVariant, date_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(date_picker().label("session").value("2026-12-09").on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_day_sets_the_value() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2026-12-09"), "{:?}", app.screen().texts());
    app.press("role:combobox").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2026-12-15").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2026-12-15") && app.shows("2026-12-15"), "{:?}", app.screen().texts());
}

#[component]
fn Window() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(date_picker().label("window").value("2026-12-01/2026-12-03").variant(DatePickerVariant::Range).on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_range_takes_two_days() {
    let (mut app, _) = start::<Window>();
    assert!(app.shows("2026-12-01 – 2026-12-03"), "{:?}", app.screen().texts());
    app.press("role:combobox").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2026-12-10").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2026-12-12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2026-12-10/2026-12-12"), "{:?}", app.screen().texts());
}

#[component]
fn Slot() -> impl IntoElement {
    view().child(date_picker().label("slot").value("2026-12-09T09:30").variant(DatePickerVariant::Time))
}

#[test]
fn a_time_shows_with_the_date() {
    let (app, _) = start::<Slot>();
    assert!(app.shows("2026-12-09 09:30"), "{:?}", app.screen().texts());
}
