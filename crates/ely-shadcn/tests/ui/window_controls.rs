//! 0284 WindowControls: each key reports; maximize turns into restore.

use ely_nsh_shadcn::window_controls;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            window_controls()
                .labels(vec!["minimize".into(), "maximize".into(), "restore".into(), "close".into()])
                .on_minimize(move || said.set("minimize".into()))
                .on_maximize(move |on: &bool| said.set(format!("maximize {on}")))
                .on_close(move || said.set("close".into())),
        )
}

#[test]
fn keys_report_and_maximize_becomes_restore() {
    let (mut app, _) = start::<Probe>();
    app.press("label:minimize").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:minimize"), "{:?}", app.screen().texts());
    app.press("label:maximize").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:maximize true"), "{:?}", app.screen().texts());
    app.press("label:restore").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:maximize false"), "{:?}", app.screen().texts());
    app.press("label:close").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}
