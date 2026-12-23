//! 0172 StepsNav: a finished step can be revisited; one ahead cannot.

use ely_nsh_shadcn::{steps_nav};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(steps_nav().label("steps").steps(vec!["power".into(), "clock".into(), "verify".into()]).current(1).step("step {n} of {total}: {step}").done("{step}, done").on_change(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:step 3 of 3: verify").ok();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:-1"), "{:?}", app.screen().texts());
    app.press("label:step 1 of 3: power, done").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:0"), "{:?}", app.screen().texts());
}
