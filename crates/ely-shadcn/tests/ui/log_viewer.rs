//! 0161 LogViewer: a level filter keeps its lines, the text filter narrows them, the follow toggle pauses, a time stands apart from its line.

use ely_nsh_shadcn::log_viewer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    log_viewer()
        .label("log")
        .lines(vec!["INFO: boot done".into(), "WARN: ch 2 peak".into(), "ERROR: rail drop".into()])
        .placeholder("filter")
        .levels(vec!["all".into(), "info".into(), "warn".into(), "error".into()])
        .follow("follow")
        .paused("paused")
}

#[test]
fn filters_narrow_and_follow_pauses() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("boot done") && app.shows("rail drop"), "{:?}", app.screen().texts());
    app.press("label:warn").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("ch 2 peak") && !app.shows("boot done"), "{:?}", app.screen().texts());
    app.press("label:all").unwrap();
    app.type_text("label:filter", "rail").unwrap();
    assert!(app.settle());
    assert!(app.shows("rail drop") && !app.shows("ch 2 peak"), "{:?}", app.screen().texts());
    app.press("follow").unwrap();
    assert!(app.settle());
    assert!(app.shows("paused"), "{:?}", app.screen().texts());
}

#[component]
fn BracketedProbe() -> impl IntoElement {
    log_viewer()
        .label("grade")
        .lines(vec!["[ERROR] FAIL test_large_floats: expected 1e308, got inf".into()])
        .placeholder("filter")
        .levels(vec!["all".into(), "error".into()])
        .follow("follow")
        .paused("paused")
}

#[test]
fn bracketed_level_with_colon_in_body_keeps_words_intact() {
    let (app, _) = start::<BracketedProbe>();
    assert!(app.shows("error") && app.shows("FAIL test_large_floats: expected 1e308, got inf"), "{:?}", app.screen().texts());
}

#[component]
fn Timed() -> impl IntoElement {
    let lines = ["2026-12-23 14:02:05.120 WARN: slow", "14:02:06Z DEBUG: flushed 3 rows", "14 rows: written", "plain words"];
    log_viewer().label("times").lines(lines.map(SharedString::from).to_vec()).levels(vec!["All".into(), "Warn".into()]).follow("follow").paused("paused")
}

#[test]
fn a_time_a_level_and_a_message_stand_apart() {
    let (app, _) = start::<Timed>();
    for words in ["2026-12-23 14:02:05.120", "Warn", "slow", "14:02:06Z", "Debug", "flushed 3 rows", "14 rows: written", "plain words"] {
        assert!(app.shows(words), "{words}: {:?}", app.screen().texts());
    }
}

#[component]
fn Long() -> impl IntoElement {
    let count = signal(60);
    let lines = move || (0..count.get()).map(|i| SharedString::from(format!("INFO: line {i}"))).collect::<Vec<_>>();
    view().child(ely_nsh_shadcn::button().label("log one").on_press(move || count.update(|n| *n += 1))).child(log_viewer().label("log").lines(lines).follow("follow").paused("paused"))
}

#[test]
fn it_opens_at_the_newest_line_and_scrolling_back_pauses_it() {
    let (mut app, _) = start::<Long>();
    assert!(app.shows("line 59") && !app.shows("line 0"), "{:?}", app.screen().texts());
    app.press("log one").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("line 60") && app.shows("follow"), "{:?}", app.screen().texts());
    app.scroll("text:line 55", px(-400.0)).unwrap();
    assert!(app.settle());
    assert!(app.shows("paused"), "{:?}", app.screen().texts());
    app.press("log one").unwrap();
    assert!(app.settle());
    assert!(!app.shows("line 61"), "a new line pulls the view back: {:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    log_viewer().label("log").lines(vec!["INFO: up".into()])
}

#[test]
fn a_log_without_words_has_no_controls() {
    let (app, seen) = start::<Wordless>();
    assert!(app.shows("up"), "{:?}", app.screen().texts());
    assert!(!seen.lock().unwrap().iter().any(|i| matches!(i, nsh_core::MountItem::Events { events, .. } if events.contains(nsh_core::EventKind::Press))));
}

#[component]
fn Accents() -> impl IntoElement {
    log_viewer().label("log").lines(vec!["ÉCHEC: disque".into(), "ОШИБКА: диск".into()])
}

#[test]
fn a_level_of_any_script_starts_with_a_capital() {
    let (app, _) = start::<Accents>();
    assert!(app.shows("Échec") && app.shows("Ошибка"), "{:?}", app.screen().texts());
}
