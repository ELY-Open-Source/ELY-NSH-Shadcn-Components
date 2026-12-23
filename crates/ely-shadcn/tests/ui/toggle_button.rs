//! 0003 ToggleButton: a press reports the flipped state; screen readers hear it pressed.

use ely_nsh_shadcn::toggle_button;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(false);
    view()
        .child(toggle_button().label("arm").pressed(move || on.get()).on_change(move |v: &bool| on.set(*v)))
        .child(text(move || format!("on:{}", on.get())))
}

#[test]
fn presses_flip_it_and_screen_readers_hear_the_state() {
    let (mut app, _) = start::<Probe>();
    app.press("ARM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:true"));
    assert_eq!(app.screen().accessibility_state("role:button[ARM]").unwrap().pressed, Some(nsh_core::Checked::True));
    app.press("ARM").unwrap();
    assert!(app.settle());
    assert!(app.shows("on:false"));
}
