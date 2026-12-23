//! 0200 DatePicker: the box opens the month; a day sets the value; a range takes two days, and a start alone goes as the calendar closes; the clear button empties it.

use ely_nsh_shadcn::{DatePickerVariant, date_picker};
use nsh_core::{platform::Os, prelude::*};

use crate::{start, start_desktop};

fn words() -> Vec<SharedString> {
    ["back", "on", "clear date", "time", "pick a day"].map(SharedString::from).to_vec()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::from("none"));
    view()
        .child(date_picker().label("session").value("2026-12-09").words(words()).on_change(move |v: &String| said.set(v.clone())))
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

#[test]
fn the_clear_button_empties_it() {
    let (mut app, _) = start::<Probe>();
    app.press("label:clear date").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("pick a day"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:clear date").unwrap(), 0, "an empty box has a clear button");
}

#[test]
fn delete_empties_it() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("pick a day"), "{:?}", app.screen().texts());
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

#[test]
fn a_start_without_an_end_goes_as_the_calendar_closes() {
    let mut app = start_desktop::<Window>();
    app.press("role:combobox").unwrap();
    assert!(app.settle());
    app.press("label:2026-12-10").unwrap();
    assert!(app.settle());
    assert!(app.shows("2026-12-10 –"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("2026-12-01 – 2026-12-03"), "the box shows a range nobody heard of: {:?}", app.screen().texts());
}

#[component]
fn Slot() -> impl IntoElement {
    let months = "ja fe ma ap my jn jl au se oc no de".split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view()
        .child(date_picker().label("slot").value("2026-12-09T09:30").variant(DatePickerVariant::Time))
        .child(date_picker().label("named").value("2026-12-09T09:30").months(months).variant(DatePickerVariant::Time))
        .child(date_picker().label("off").value("2026-12-09").words(words()).disabled(true))
}

#[test]
fn a_time_shows_with_the_date_and_a_disabled_box_has_no_clear_button() {
    let (app, _) = start::<Slot>();
    assert!(app.shows("2026-12-09 09:30") && app.shows("de 9, 2026, 09:30"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:clear date").unwrap(), 0);
}
