//! 0113 Tab: a press reports it; screen readers hear a tab and its selected state.

use ely_nsh_shadcn::tab;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(0_u32);
    view()
        .flex_row()
        .child(tab().label("preamp").selected(move || on.get() == 0).on_press(move || on.set(0)))
        .child(tab().label("eq").selected(move || on.get() == 1).on_press(move || on.set(1)))
        .child(text(move || format!("on:{}", on.get())))
}

#[test]
fn press_selects() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:tab[eq]").unwrap());
    app.press("label:eq").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:1"), "{:?}", app.screen().texts());
}
