//! 0048 PowerToggle: a press powers it; the status word follows.

use ely_nsh_shadcn::power_toggle;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(false);
    view()
        .child(power_toggle().label("power").on("online").off("standby").on_change(move |v: &bool| on.set(*v)))
        .child(text(move || format!("on:{}", on.get())))
}

#[test]
fn a_press_powers_it() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("standby"));
    app.press("label:power").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:true"));
    assert!(app.shows("online"), "{:?}", app.screen().texts());
}
