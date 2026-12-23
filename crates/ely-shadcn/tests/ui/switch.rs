//! 0043 Switch: a press flips it; the state word follows and screen readers hear it checked.

use ely_nsh_shadcn::switch;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(false);
    view()
        .child(switch().label("phantom").on("live").off("idle").on_change(move |v: &bool| on.set(*v)))
        .child(text(move || format!("on:{}", on.get())))
}

#[test]
fn a_press_flips_it() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("idle"));
    app.press("label:phantom").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:true"), "{:?}", app.screen().texts());
    assert!(app.shows("live"));
    assert_eq!(app.screen().accessibility_state("label:phantom").unwrap().checked, Some(nsh_core::Checked::True));
}
