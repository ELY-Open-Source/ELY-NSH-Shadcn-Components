//! 0208 AgendaView: events group by day in date order; today's heading is marked; a press reports one; the compact look leaves out the detail; no events shows the empty line.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{AgendaViewVariant, agenda_view};
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_on};

fn names(words: &str) -> Vec<SharedString> {
    words.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

fn events() -> Vec<Vec<SharedString>> {
    [["2026-12-11", "13:00", "14:00", "vocals", "booth b"], ["2026-12-10", "09:00", "11:30", "drums", "room a"], ["2026-12-10", "15:00", "16:00", "mix", "control a"], ["soon", "x", "y", "lost", ""]]
        .iter()
        .map(|e| e.iter().map(|f| SharedString::from(f.to_string())).collect())
        .collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(agenda_view().label("agenda").events(events()).weekdays(names("su mo tu we th fr sa")).months(names("ja fe ma ap my jn jl au se oc no de")).today("now").on_select(move |i: &u32| said.set(format!("select {i}"))))
        .child(agenda_view().label("none").empty("nothing booked").variant(AgendaViewVariant::Compact))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn days_group_and_a_press_reports() {
    let (mut app, _) = start::<Probe>();
    let texts = app.screen().texts().join("|");
    assert!(texts.find("drums") < texts.find("mix") && texts.find("mix") < texts.find("vocals"), "{texts}");
    assert!(app.shows("th, de 10") && app.shows("fr, de 11") && app.shows("room a") && app.shows("nothing booked"), "{texts}");
    assert!(!app.shows("now") && !app.shows("lost"), "{texts}");
    app.press("label:vocals 13:00–14:00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:select 0"), "{:?}", app.screen().texts());
    assert!(app.screen().selected("label:vocals 13:00–14:00").unwrap());
}

#[component]
fn Today() -> impl IntoElement {
    let today = SharedString::from(chrono::Local::now().format("%Y-%m-%d").to_string());
    let event = ["", "09:00", "10:00", "drums", "room a"].map(SharedString::from);
    let event = vec![[&[today], &event[1..]].concat()];
    view().child(agenda_view().label("agenda").events(event).today("now").variant(AgendaViewVariant::Compact))
}

#[test]
fn todays_heading_is_marked_and_the_compact_look_has_no_detail() {
    let (app, _) = start::<Today>();
    assert!(app.shows("now") && app.shows("drums") && !app.shows("room a"), "{:?}", app.screen().texts());
}

#[component]
fn Nights() -> impl IntoElement {
    let day = |ahead: i64| SharedString::from((chrono::Local::now().date_naive() + chrono::Duration::days(ahead)).format("%Y-%m-%d").to_string());
    let event = |ahead: i64, name: &str| vec![day(ahead), "09:00".into(), "10:00".into(), SharedString::from(name.to_string())];
    view().child(agenda_view().label("agenda").events(vec![event(0, "drums"), event(1, "vocals")]).today("now"))
}

#[test]
fn the_mark_moves_on_at_midnight() {
    let late = chrono::Local::now().date_naive().and_hms_opt(23, 59, 0).unwrap().and_local_timezone(chrono::Local).unwrap();
    let (mut app, _) = start_on::<Nights>(Clock::manual(SystemTime::from(late)));
    let marked = |app: &nsh_testing::Headless| {
        let texts = app.screen().texts().join("|");
        (texts.find("drums"), texts.find("now"), texts.find("vocals"))
    };
    let (drums, now, _) = marked(&app);
    assert!(now < drums);
    app.run_for(Duration::from_secs(120)).unwrap();
    assert!(app.settle());
    let (drums, now, vocals) = marked(&app);
    assert!(drums < now && now < vocals, "yesterday is still marked: {:?}", app.screen().texts());
}
