//! 0054 Rating: a press on a step lights every step up to it; screen readers hear the chosen step selected.

use ely_nsh_shadcn::rating;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(0_u32);
    view()
        .child(rating().label("quality").value(2).step("{n} of {total}").format("{n}/{total}").on_change(move |v: &u32| value.set(*v)))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_press_chooses_the_step() {
    let (mut app, _) = start::<Probe>();
    app.press("label:4 of 5").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:4") && app.shows("4/5"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:4 of 5").unwrap().checked, Some(nsh_core::Checked::True));
    assert_eq!(app.screen().accessibility_state("label:2 of 5").unwrap().checked, Some(nsh_core::Checked::False));
}
