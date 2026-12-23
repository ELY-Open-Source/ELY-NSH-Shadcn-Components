//! 0199 Calendar: a press picks a day; a range takes two presses; the picked day keeps its ink under the pointer.

use ely_nsh_shadcn::calendar;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let names = |s: &str| s.split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view()
        .child(calendar().label("bookings").value("2026-12-09").controls(names("back on")).weekdays(names("su mo tu we th fr sa")).months(names("ja fe ma ap my jn jl au se oc no de")).on_change(move |v: &String| said.set(format!("one {v}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_picks_and_a_range_takes_two() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("DE") && app.shows("SU"), "{:?}", app.screen().texts());
    app.press("label:on").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("JA"), "{:?}", app.screen().texts());
    app.press("label:back").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:15").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:one 2026-12-15"), "{:?}", app.screen().texts());
}

#[component]
fn Window() -> impl IntoElement {
    let said = signal(String::new());
    let names = |s: &str| s.split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view().child(calendar().label("window").value("2026-12-01/2026-12-03").weekdays(names("su mo tu we th fr sa")).months(names("ja fe ma ap my jn jl au se oc no de")).on_change(move |v: &String| said.set(v.clone()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_range_ends_on_the_second_press() {
    let (mut app, _) = start::<Window>();
    app.press("text:10").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
    app.press("text:12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2026-12-10/2026-12-12"), "{:?}", app.screen().texts());
}

#[test]
fn the_picked_day_keeps_its_ink_under_the_pointer() {
    let mut app = start_desktop::<Probe>();
    let day = format!("view:{}", app.screen().press_target("text:9").unwrap().unwrap());
    let resting = app.screen().view_style(&day).unwrap().unwrap().background_color;
    app.hover("text:9").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().view_style(&day).unwrap().unwrap().background_color, resting, "the picked day turns gray under the pointer, under its paper number");
}
