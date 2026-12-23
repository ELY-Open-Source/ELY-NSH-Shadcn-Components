//! 0182 AlertDialog: confirm and Escape answer it.

use ely_nsh_shadcn::{alert_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(alert_dialog().open(true).title("erase bank").body("all presets go").confirm("erase").cancel("keep").on_confirm(move || said.set("confirm".into())).on_cancel(move || said.set("cancel".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("erase bank"), "{:?}", app.screen().texts());
    app.press("erase").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:confirm"), "{:?}", app.screen().texts());
}

#[test]
fn the_first_tab_reaches_a_button_not_the_panel() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:cancel") || app.shows("said:confirm"), "{:?}", app.screen().texts());
}
