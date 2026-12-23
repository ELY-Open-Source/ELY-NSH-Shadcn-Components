//! 0071 RelativeTime: the age picks the words for its unit and keeps up with the clock; a moment to come reads as now.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::relative_time;
use nsh_core::{prelude::*, time::{Clock, unix_ms}};

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop, start_on};

fn units() -> Vec<SharedString> {
    vec!["now".into(), "{n}s".into(), "{n}m".into(), "{n}h".into(), "{n}d".into()]
}

#[component]
fn Probe() -> impl IntoElement {
    view().child(relative_time().time(unix_ms() - 3.0 * 3_600_000.0).label("synced").units(units()))
}

#[test]
fn hours_use_the_hour_template() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("3h"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:synced 3h").unwrap());
}

#[component]
fn Ticking() -> impl IntoElement {
    view()
        .child(relative_time().time(unix_ms() - 57_000.0).label("built").units(units()))
        .child(relative_time().time(unix_ms() + 60_000.0).label("planned").units(units()))
        .child(relative_time().time(unix_ms()).label("wordless"))
}

#[test]
fn the_words_keep_up_with_the_clock() {
    let (mut app, _) = start_on::<Ticking>(Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)));
    assert!(app.screen().matches("label:built 57s").unwrap(), "{:?}", app.screen().texts());
    app.run_for(Duration::from_secs(4)).unwrap();
    assert!(app.screen().matches("label:built 1m").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn a_moment_to_come_reads_as_now_and_missing_words_as_nothing() {
    let (app, _) = start_on::<Ticking>(Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)));
    assert!(app.screen().matches("label:planned now").unwrap(), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:wordless").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(relative_time().label(LONG_LABEL).units(units())).child(view().flex_row().child(relative_time().label(LONG_LABEL).units(units())))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}

#[component]
fn Lost() -> impl IntoElement {
    view().children([f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(|time| relative_time().time(time).label("lost").units(units())))
}

#[test]
fn no_moment_reads_as_a_dash() {
    let (app, _) = start::<Lost>();
    assert_eq!(app.screen().count("label:lost –"), Ok(3), "{:?}", app.screen().texts());
}
