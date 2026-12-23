//! 0283 WindowTitleBar: the name, the document and the unsaved mark show; a saved document has no mark; a bar too narrow leaves the document out.

use ely_nsh_shadcn::{WindowControlsVariant, button, window_controls, window_title_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let edited = signal(SharedString::from("modified"));
    view()
        .child(button().label("save").on_press(move || edited.set(SharedString::default())))
        .child(window_title_bar().title("console").document("rack / slot.toml").edited(move || edited.get()))
}

#[test]
fn shows_document_and_drops_the_mark_on_save() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("console"), "{:?}", app.screen().texts());
    assert!(app.shows("rack / slot.toml"), "{:?}", app.screen().texts());
    assert!(app.shows("modified"), "{:?}", app.screen().texts());
    app.press("save").unwrap();
    assert!(app.settle());
    assert!(!app.shows("modified"), "{:?}", app.screen().texts());
}

#[component]
fn Crowded() -> impl IntoElement {
    window_title_bar()
        .title("console")
        .document("a / path / that / goes / on / for / longer / than / a / phone.toml")
        .edited("modified")
        .child(window_controls().labels(vec!["minimize".into(), "maximize".into(), "restore".into(), "close".into()]).variant(WindowControlsVariant::Mac))
}

#[test]
fn a_narrow_bar_keeps_the_name_the_mark_and_the_buttons() {
    let (app, _) = start::<Crowded>();
    assert!(app.shows("console") && app.shows("modified") && app.screen().matches("label:close").unwrap(), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.contains("phone.toml")), "{:?}", app.screen().texts());
}
