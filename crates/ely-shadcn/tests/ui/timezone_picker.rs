//! 0209 TimezonePicker: a row chooses its zone; the box shows its offset and clock; the clear button and Delete empty it; the search takes a name or an offset.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{TimezonePickerVariant, timezone_picker};
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_desktop, start_on};

fn zones() -> Vec<Vec<SharedString>> {
    [["utc", "+00:00"], ["tokyo", "+09:00"], ["delhi", "+05:30"]].iter().map(|z| z.iter().map(|f| SharedString::from(f.to_string())).collect()).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    let words = ["clear zone", "find", "no zone"].map(SharedString::from).to_vec();
    view()
        .child(timezone_picker().label("zone").zones(zones()).placeholder("pick").words(words).on_change(move |v: &String| value.set(v.clone())))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_row_chooses_and_the_clear_button_empties() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("pick"), "{:?}", app.screen().texts());
    app.press("label:zone").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("+05:30"), "{:?}", app.screen().texts());
    app.press("label:tokyo").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:tokyo") && app.shows("+09:00"), "{:?}", app.screen().texts());
    app.press("label:clear zone").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:") && app.shows("pick"), "{:?}", app.screen().texts());
}

#[test]
fn the_search_takes_an_offset_too() {
    let (mut app, _) = start::<Probe>();
    app.press("label:zone").unwrap();
    assert!(app.settle());
    app.type_text("label:find", "+05").unwrap();
    assert!(app.settle());
    assert!(app.shows("delhi") && !app.shows("tokyo"), "{:?}", app.screen().texts());
}

#[component]
fn Bar() -> impl IntoElement {
    view().child(timezone_picker().label("zone").zones(zones()).value(Some(SharedString::from("utc"))).variant(TimezonePickerVariant::Ghost))
}

#[test]
fn the_clock_follows_the_time_and_the_ghost_look_has_no_label() {
    let clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_798_000_000));
    let (mut app, _) = start_on::<Bar>(clock);
    let reading = |app: &nsh_testing::Headless| app.screen().texts().into_iter().find(|t| t.len() == 5 && t.contains(':') && !t.starts_with('+')).map(str::to_string);
    let before = reading(&app).expect("the clock shows");
    assert!(!app.shows("zone"), "{:?}", app.screen().texts());
    app.run_for(Duration::from_secs(61)).unwrap();
    assert!(app.settle());
    assert_ne!(reading(&app), Some(before), "the clock stands still");
}

#[test]
fn delete_on_the_closed_box_empties_it() {
    let mut app = start_desktop::<Probe>();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:utc"), "{:?}", app.screen().texts());
    app.press_key("delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:") && app.shows("pick"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(timezone_picker().label("zone").zones(vec![vec!["lab".into()], vec!["moon".into(), "soon".into()]]).value(Some(SharedString::from("lab"))).placeholder("pick"))
}

#[test]
fn a_zone_without_an_offset_is_chosen_and_has_no_clock() {
    let (mut app, _) = start::<Bare>();
    assert!(app.shows("lab") && !app.shows("pick"), "{:?}", app.screen().texts());
    app.press("label:zone").unwrap();
    assert!(app.settle());
    assert!(app.screen().texts().iter().all(|t| !t.contains(':')), "a clock without an offset: {:?}", app.screen().texts());
}
