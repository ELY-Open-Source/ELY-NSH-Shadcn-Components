//! 0041 Checkbox: a press flips it and reports the value; an error is shown and heard as invalid.

use ely_nsh_shadcn::checkbox;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(false);
    view()
        .child(checkbox().label("arm").error(move || if on.get() { "" } else { "arm it" }).on_change(move |v: &bool| on.set(*v)))
        .child(text(move || format!("on:{}", on.get())))
}

#[test]
fn a_press_flips_it_and_clears_the_error() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("arm it"));
    assert!(app.screen().accessibility_state("label:arm").unwrap().invalid);
    app.press("label:arm").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:true"), "{:?}", app.screen().texts());
    assert!(!app.shows("arm it"));
    assert_eq!(app.screen().accessibility_state("label:arm").unwrap().checked, Some(nsh_core::Checked::True));
}
