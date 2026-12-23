//! 0160 JsonViewer: keys show with their values, a row folds away what it holds, a bad document shows the parser's message.

use ely_nsh_shadcn::{JsonViewerVariant, json_viewer};
use nsh_core::prelude::*;

use crate::start;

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
