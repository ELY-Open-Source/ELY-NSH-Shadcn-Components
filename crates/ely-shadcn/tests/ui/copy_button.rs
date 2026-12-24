//! 0008 CopyButton: a press puts the value on the clipboard and reports it.

use ely_nsh_shadcn::copy_button;
use nsh_core::{EventKind, EventPayload, PayloadValue, ROOT_ID, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let copies = signal(0);
    view()
        .child(copy_button().value("0x5f3a").label("copy address").on_copy(move || copies.update(|n| *n += 1)))
        .child(text(move || format!("copies:{}", copies.get())))
}

#[test]
fn a_press_copies_the_value() {
    let (mut app, _) = start::<Probe>();
    app.press("label:copy address").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().clipboard(), Some("0x5f3a"));
    assert!(app.shows("copies:1"));
}

#[component]
fn Swapped() -> impl IntoElement {
    let (value, copies) = (signal(SharedString::from("old")), signal(0));
    view()
        .child(copy_button().value(value).label("copy").on_copy(move || copies.update(|n| *n += 1)))
        .child(ely_nsh_shadcn::button().label("swap").on_press(move || value.set("new".into())))
        .child(text(move || format!("copies:{}", copies.get())))
}

#[test]
fn a_value_that_went_while_it_was_copied_is_not_reported() {
    let (mut app, _) = start::<Swapped>();
    app.set_environment("the platform reports its writes", |e| e.clipboard_write_result = true).unwrap();
    let written = |app: &mut nsh_testing::Headless| {
        app.engine().control().dispatch_event(ROOT_ID, EventKind::ClipboardWrite, EventPayload::Map(vec![("written", PayloadValue::Bool(true))]));
        assert!(app.settle(), "the app never settled");
    };
    app.press("label:copy").unwrap();
    app.press("label:swap").unwrap();
    assert!(app.shows("copies:0"), "the write was answered early");
    written(&mut app);
    assert!(app.shows("copies:0"), "{:?}", app.screen().texts());
    app.press("label:copy").unwrap();
    written(&mut app);
    assert!(app.shows("copies:1"), "{:?}", app.screen().texts());
}
