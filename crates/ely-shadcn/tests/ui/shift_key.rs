//! 0316 ShiftKey: a latched shift lets a secondary key fire.

use ely_nsh_shadcn::shift_key;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            shift_key()
                .labels(vec!["shift".into(), "latched".into(), "hold shift".into()])
                .secondary(vec!["fine".into(), "save".into()])
                .on_shift(move |on: &bool| said.set(format!("shift {on}")))
                .on_select(move |i: &u32| said.set(format!("select {i}"))),
        )
}

#[test]
fn latch_then_select() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:shift true"), "{:?}", app.screen().texts());
    assert!(app.shows("latched"), "{:?}", app.screen().texts());
    app.press("label:save").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(shift_key().secondary(vec!["fine".into(), "".into()]))
}

#[test]
fn no_key_or_function_without_a_name() {
    start::<Bare>();
}
