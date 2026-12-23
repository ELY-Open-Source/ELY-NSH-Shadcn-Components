//! 0283 WindowTitleBar: the name, the document and the unsaved mark show; a saved document has no mark.

use ely_nsh_shadcn::window_title_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let edited = signal(SharedString::from("modified"));
    view()
        .child(view().test_id("save").on_press(move || edited.set(SharedString::default())).child(text("save")))
        .child(window_title_bar().title("console").document("rack / slot.toml").edited(move || edited.get()))
}

#[test]
fn shows_document_and_drops_the_mark_on_save() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("CONSOLE"), "{:?}", app.screen().texts());
    assert!(app.shows("rack / slot.toml"), "{:?}", app.screen().texts());
    assert!(app.shows("MODIFIED"), "{:?}", app.screen().texts());
    app.press("id:save").unwrap();
    assert!(app.settle());
    assert!(!app.shows("MODIFIED"), "{:?}", app.screen().texts());
}
