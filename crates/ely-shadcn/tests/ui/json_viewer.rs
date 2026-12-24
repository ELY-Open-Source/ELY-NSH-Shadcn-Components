//! 0160 JsonViewer: keys show with their values, a row folds away what it holds, a bad document shows the parser's message.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{JsonViewerVariant, json_viewer, tokens::motion};
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_on, start_wide};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(json_viewer().label("patch").source(r#"{"slot":4,"clock":{"hz":48000}}"#).expand("open").collapse("fold").copy("copy").copied("copied"))
        .child(json_viewer().label("broken").source("{nope"))
}

#[test]
fn nodes_fold_and_errors_show() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("48000") && app.shows("slot:"), "{:?}", app.screen().texts());
    assert!(app.screen().texts().iter().any(|t| t.contains("line 1")), "{:?}", app.screen().texts());
    app.press("label:fold clock").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("48000") && app.shows("{ 1 }"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:open clock").unwrap().expanded, Some(false));
    app.press("label:open clock").unwrap();
    assert!(app.settle());
    assert!(app.shows("48000"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    let source = r#"{"a/b":{"x":1},"a":{"b":{"y":2}},"none":{},"list":[],"said":"a \"b\"\n"}"#;
    view().child(json_viewer().label("odd").source(source).expand("open").collapse("fold")).child(json_viewer().label("text").source("[1.50,null]").variant(JsonViewerVariant::Text))
}

#[test]
fn keys_that_look_like_paths_fold_apart_and_text_keeps_its_escapes() {
    let (mut app, _) = start::<Odd>();
    assert!(app.shows("{}") && app.shows("[]") && app.shows(r#""a \"b\"\n""#), "{:?}", app.screen().texts());
    app.press("label:fold a/b").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("x:") && app.shows("y:"), "{:?}", app.screen().texts());
}

#[test]
fn copying_again_keeps_the_word_its_whole_time() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    let most = Duration::from_millis((motion::HOLD * 0.7) as u64);
    for _ in 0..2 {
        app.press("label:copy").unwrap();
        app.run_for(most).unwrap();
        assert!(app.shows("copied"), "{:?}", app.screen().texts());
    }
    app.run_for(most).unwrap();
    assert!(!app.shows("copied"), "{:?}", app.screen().texts());
}

const PHONE: Points = Points(320.0);

/// `depth` objects in one another around a number.
fn nested(depth: usize) -> String {
    format!("{}42{}", r#"{"level":"#.repeat(depth), "}".repeat(depth))
}

static DEPTH: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[component]
fn Deep() -> impl IntoElement {
    let source = nested(DEPTH.load(std::sync::atomic::Ordering::SeqCst));
    view().w(PHONE).child(json_viewer().label("deep").source(source.clone())).child(json_viewer().label("text").source(source).variant(JsonViewerVariant::Text))
}

#[test]
fn a_document_of_any_depth_scrolls_to_its_last_level() {
    for depth in [1, 5, 10, 20, 60] {
        DEPTH.store(depth, std::sync::atomic::Ordering::SeqCst);
        let (mut app, _) = start_wide::<Deep>(PHONE);
        let value = |app: &nsh_testing::Headless| app.screen().layout("text:42").unwrap().unwrap();
        assert!(value(&app).bounds.size.width >= px(44.0), "{depth}: {:?}", value(&app).bounds);
        if value(&app).bounds.origin.x + value(&app).bounds.size.width > PHONE {
            app.scroll("text:42", px(2000.0)).unwrap_or_else(|e| panic!("{depth}: {e}"));
        }
        let at = value(&app).bounds;
        assert!(at.origin.x >= px(0.0) && at.origin.x + at.size.width <= PHONE, "{depth}: {at:?}");
        let text = app.screen().layout_nodes().into_iter().filter(|n| n.text.as_ref().is_some_and(|t| t.text.text.contains("42") && t.text.text != "42")).collect::<Vec<_>>();
        assert!(!text.is_empty() && text.iter().all(|n| n.text.as_ref().unwrap().content.size.width <= n.bounds.size.width + px(0.5)), "{depth}: the text is cut");
    }
}

#[component]
fn Replaced() -> impl IntoElement {
    let source = signal(SharedString::from("[1]"));
    view().child(ely_nsh_shadcn::button().label("swap").on_press(move || source.set("[2]".into()))).child(json_viewer().label("patch").source(source).copy("copy").copied("copied"))
}

#[test]
fn the_word_goes_with_the_document_it_was_for() {
    let (mut app, _) = start_on::<Replaced>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    let part = Duration::from_millis((motion::HOLD * 0.7) as u64);
    app.press("label:copy").unwrap();
    assert!(app.shows("copied"), "{:?}", app.screen().texts());
    app.press("swap").unwrap();
    assert!(app.shows("2") && !app.shows("copied"), "{:?}", app.screen().texts());
    app.run_for(part).unwrap();
    app.press("label:copy").unwrap();
    app.run_for(part).unwrap();
    assert!(app.shows("copied"), "the first copy's time ended the second's: {:?}", app.screen().texts());
}
