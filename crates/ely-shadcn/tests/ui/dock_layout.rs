//! 0287 DockLayout: the panels' tabs and text show; closing a tab reports its panel.

use ely_nsh_shadcn::dock_layout;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            dock_layout()
                .label("dock")
                .panels(vec!["mixer".into(), "patchbay".into(), "scope".into(), "meters".into(), "logs".into()])
                .bodies(vec!["strips".into(), "routing".into(), "trace".into(), "peaks".into(), "events".into()])
                .labels(vec!["close {panel}".into(), "drop here".into()])
                .on_close(move |i: &u32| said.set(format!("close {i}"))),
        )
}

#[test]
fn tabs_show_and_close_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("mixer"), "{:?}", app.screen().texts());
    assert!(app.shows("strips"), "{:?}", app.screen().texts());
    app.press("label:close patchbay").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close 1"), "{:?}", app.screen().texts());
    assert!(!app.shows("patchbay"), "{:?}", app.screen().texts());
}
