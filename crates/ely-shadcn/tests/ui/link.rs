//! 0066 Link: a press and Enter report it; screen readers hear a link.

use ely_nsh_shadcn::link;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let count = signal(0);
    view().child(link().text("reference").on_press(move || count.update(|c| *c += 1))).child(text(move || format!("presses:{}", count.get())))
}

#[test]
fn press_and_enter_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:link[reference]").unwrap());
    app.press("label:reference").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("presses:1"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("presses:2"), "{:?}", app.screen().texts());
}
