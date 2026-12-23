//! 0046 ToggleChip: a press latches it and screen readers hear it pressed; another press releases it.

use ely_nsh_shadcn::toggle_chip;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(false);
    view().child(toggle_chip().label("solo").on_change(move |v: &bool| on.set(*v))).child(text(move || format!("on:{}", on.get())))
}

#[test]
fn presses_latch_and_release() {
    let (mut app, _) = start::<Probe>();
    app.press("label:solo").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:true"));
    assert_eq!(app.screen().accessibility_state("label:solo").unwrap().pressed, Some(nsh_core::Checked::True));
    app.press("label:solo").unwrap();
    assert!(app.settle());
    assert!(app.shows("on:false"));
}
