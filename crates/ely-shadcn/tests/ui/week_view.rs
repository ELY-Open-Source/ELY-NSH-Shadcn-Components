//! 0206 WeekView: bookings show in their day columns; a press reports one; the day look shows one column.

use ely_nsh_shadcn::{WeekViewVariant, week_view};
use nsh_core::prelude::*;

use crate::start;

fn events() -> Vec<Vec<SharedString>> {
    [["0", "09:00", "11:30", "drums", "room a"], ["2", "13:00", "14:00", "vocals", "booth b"], ["bad", "x", "y", "lost", ""]]
        .iter()
        .map(|e| e.iter().map(|f| SharedString::from(f.to_string())).collect())
        .collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let names = "su mo tu we th fr sa".split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view()
        .child(week_view().label("week").start("2026-12-06").events(events()).weekdays(names).now("now").on_select(move |i: &u32| said.set(format!("select {i}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_booking_press_reports_it() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("su") && app.shows("12") && app.shows("09:00–11:30") && app.shows("vocals"), "{:?}", app.screen().texts());
    assert!(!app.shows("lost"), "{:?}", app.screen().texts());
    app.press("label:vocals 13:00–14:00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
}

#[component]
fn Day() -> impl IntoElement {
    view().child(week_view().label("day").start("2026-12-06").events(events()).variant(WeekViewVariant::Day))
}

#[test]
fn the_day_look_shows_one_column() {
    let (app, _) = start::<Day>();
    assert!(app.shows("drums") && !app.shows("vocals"), "{:?}", app.screen().texts());
}
