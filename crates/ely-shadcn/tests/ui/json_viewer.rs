//! 0160 JsonViewer: keys show with their values, a node folds away its children, a bad document shows the parser's message.

use ely_nsh_shadcn::json_viewer;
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
    assert!(!app.shows("48000") && app.shows("{} 1"), "{:?}", app.screen().texts());
    app.press("label:open clock").unwrap();
    assert!(app.settle());
    assert!(app.shows("48000"), "{:?}", app.screen().texts());
}
