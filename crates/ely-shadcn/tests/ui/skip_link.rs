//! 0120 SkipLink: a press and Enter from the keyboard report it; screen readers hear a link.

use ely_nsh_shadcn::skip_link;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let skips = signal(0);
    view().relative().child(skip_link().label("skip to main").on_press(move || skips.update(|s| *s += 1))).child(text(move || format!("skips:{}", skips.get())))
}

#[test]
fn press_and_enter_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:link[skip to main]").unwrap());
    app.press("label:skip to main").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("skips:1"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("skips:2"), "{:?}", app.screen().texts());
}
