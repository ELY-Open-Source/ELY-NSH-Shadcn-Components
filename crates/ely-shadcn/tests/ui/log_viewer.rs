//! 0161 LogViewer: a level filter keeps its lines, the text filter narrows them, the follow key pauses.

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
    app.press("FOLLOW").unwrap();
    assert!(app.settle());
    assert!(app.shows("PAUSED"), "{:?}", app.screen().texts());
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
    assert!(app.shows("ERROR") && app.shows("FAIL test_large_floats: expected 1e308, got inf"), "{:?}", app.screen().texts());
}
