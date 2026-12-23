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
