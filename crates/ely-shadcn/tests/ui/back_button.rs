//! 0117 BackButton: a press reports it; the ghost look names the previous screen.

use ely_nsh_shadcn::{BackButtonVariant, back_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let back = signal(0);
    view()
        .child(back_button().label("back").announce("go back").on_press(move || back.update(|b| *b += 1)))
        .child(back_button().label("back").announce("to rack").parent("rack a1").variant(BackButtonVariant::Ghost))
        .child(text(move || format!("back:{}", back.get())))
}

#[test]
fn press_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("back") && app.shows("rack a1"), "{:?}", app.screen().texts());
    app.press("label:go back").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("back:1"), "{:?}", app.screen().texts());
}
