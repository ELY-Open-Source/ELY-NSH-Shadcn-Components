//! 0008 CopyButton: a press puts the value on the clipboard and reports it.

use ely_nsh_shadcn::copy_button;
use nsh_core::prelude::*;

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
