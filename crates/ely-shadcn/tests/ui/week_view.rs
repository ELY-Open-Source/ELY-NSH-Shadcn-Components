//! 0206 WeekView: events show in their day's column, those that meet side by side; a press reports one; the day look shows one column; the line follows the clock.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{WeekViewVariant, week_view};
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_on};

fn rows(events: &[[&str; 6]]) -> Vec<Vec<SharedString>> {
    events.iter().map(|e| e.iter().map(|f| SharedString::from(f.to_string())).collect()).collect()
}

fn events() -> Vec<Vec<SharedString>> {
    rows(&[["0", "09:00", "11:30", "drums", "room a", "2"], ["2", "13:00", "14:00", "vocals", "booth b", ""], ["bad", "x", "y", "lost", "", ""]])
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
fn an_event_press_reports_it() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("su") && app.shows("12") && app.shows("09:00–11:30") && app.shows("vocals"), "{:?}", app.screen().texts());
    assert!(!app.shows("lost"), "{:?}", app.screen().texts());
    app.press("label:vocals 13:00–14:00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
    assert!(app.screen().selected("label:vocals 13:00–14:00").unwrap());
}

#[component]
fn Day() -> impl IntoElement {
    view().child(week_view().label("day").start("2026-12-06").events([events(), rows(&[["0", "10:00", "12:00", "bass", "room b", ""]])].concat()).variant(WeekViewVariant::Day))
}

#[test]
fn the_day_look_shows_one_column_and_events_that_meet_share_it() {
    let (app, _) = start::<Day>();
    assert!(app.shows("drums") && !app.shows("vocals"), "{:?}", app.screen().texts());
    let nodes = app.screen().layout_nodes();
    let frame = |name: &str| nodes.iter().find(|n| n.id == app.screen().press_target(&format!("label:{name}")).unwrap().unwrap()).unwrap().bounds;
    let (drums, bass) = (frame("drums 09:00–11:30"), frame("bass 10:00–12:00"));
    assert!(drums.origin.x + drums.size.width <= bass.origin.x + px(0.5), "two events at once cover each other: {drums:?} {bass:?}");
}

#[component]
fn Today() -> impl IntoElement {
    view().child(week_view().label("day").now("now").variant(WeekViewVariant::Day))
}

#[test]
fn the_line_moves_with_the_clock_and_shows_only_within_the_hours() {
    let evening = chrono::Local::now().date_naive().and_hms_opt(17, 58, 0).unwrap().and_local_timezone(chrono::Local).unwrap();
    let clock = Clock::manual(SystemTime::from(evening));
    let (mut app, _) = start_on::<Today>(clock);
    assert!(app.screen().matches("label:now").unwrap(), "there is no line before the last hour ends");
    app.run_for(Duration::from_secs(180)).unwrap();
    assert!(app.settle());
    let line = app.screen().layout_nodes().into_iter().find(|n| Some(n.id) == app.screen().id("label:now").ok());
    assert!(line.is_none_or(|n| n.hidden), "the line shows past the last hour");
}

#[test]
fn a_schedule_of_today_goes_on_at_midnight() {
    let late = chrono::Local::now().date_naive().and_hms_opt(23, 59, 0).unwrap().and_local_timezone(chrono::Local).unwrap();
    let (mut app, _) = start_on::<Today>(Clock::manual(SystemTime::from(late)));
    let day = |ahead: i64| (late.date_naive() + chrono::Duration::days(ahead)).format("%-d").to_string();
    assert!(app.shows(&day(0)));
    app.run_for(Duration::from_secs(120)).unwrap();
    assert!(app.settle());
    assert!(app.shows(&day(1)) && !app.shows(&day(0)), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(week_view().label("day").events(rows(&[["0", "22:00", "01:00", "drums", "", ""]])).variant(WeekViewVariant::Day))
}

#[test]
fn copy_left_out_is_not_read_and_a_night_goes_on_to_midnight() {
    let noon = chrono::Local::now().date_naive().and_hms_opt(12, 0, 0).unwrap().and_local_timezone(chrono::Local).unwrap();
    let (app, seen) = start_on::<Bare>(Clock::manual(SystemTime::from(noon)));
    assert_eq!(app.screen().count("role:image").unwrap(), 0, "a line without a name is read");
    assert!(app.screen().texts().iter().all(|t| !t.is_empty()), "an empty weekday: {:?}", app.screen().texts());
    let hinted = seen.lock().unwrap().iter().any(|item| matches!(item, nsh_core::MountItem::ViewProps { props, .. } if props.accessibility.hint.as_deref() == Some("")));
    assert!(!hinted, "an event without a detail has an empty hint");
    assert!(app.shows("23:00"), "the hours end before the event: {:?}", app.screen().texts());
}
