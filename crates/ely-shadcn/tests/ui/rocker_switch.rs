//! 0047 RockerSwitch: a press rocks it to the other half; screen readers hear a switch; long markings widen the halves.

use ely_nsh_shadcn::rocker_switch;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(true);
    view()
        .child(rocker_switch().label("relay").on("i").off("o").checked(true).on_change(move |v: &bool| on.set(*v)))
        .child(rocker_switch().label("feed").on("paper").off("live"))
        .child(text(move || format!("on:{}", on.get())))
}

#[test]
fn a_press_rocks_it_off() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("i") && app.shows("o"));
    app.press("label:relay").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:false"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:relay").unwrap().checked, Some(nsh_core::Checked::False));
}
