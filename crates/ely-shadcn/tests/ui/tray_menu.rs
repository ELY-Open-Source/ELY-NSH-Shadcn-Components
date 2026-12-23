//! 0290 TrayMenu: the key opens the actions; a chosen one reports its index.

use ely_nsh_shadcn::tray_menu;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            tray_menu()
                .label("tray")
                .tooltip("console")
                .title("48 khz")
                .items(vec!["open".into(), "calibrate".into(), "quit".into()])
                .on_select(move |i: &u32| said.set(format!("select {i}"))),
        )
}

#[test]
fn opens_and_reports_the_action() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("48 khz"), "{:?}", app.screen().texts());
    app.press("label:tray").unwrap();
    assert!(app.settle());
    app.press("label:calibrate").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
}

#[component]
fn Quiet() -> impl IntoElement {
    view().child(tray_menu().label("bare").items(vec!["quit".into()]))
}

#[test]
fn a_tray_without_a_status_leaves_no_empty_words() {
    let (app, _) = start::<Quiet>();
    assert!(!app.screen().layout_nodes().iter().any(|n| n.text.as_ref().is_some_and(|t| t.text.text.is_empty())), "an empty text takes a gap");
}
