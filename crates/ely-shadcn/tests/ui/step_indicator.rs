//! 0118 StepIndicator: screen readers hear each step with its number, name and state, and the current one as current.

use std::time::SystemTime;

use ely_nsh_shadcn::step_indicator;
use nsh_core::{AccessibilityCurrent, prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let steps = vec!["warm".into(), "zero".into(), "trim".into()];
    view().w(px(300.0)).child(step_indicator().items(steps).value(1).step_label("step {n} of {total}: {name}, {state}").complete("done").current("now").upcoming("next"))
}

#[test]
fn steps_are_named_with_state() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    let screen = app.screen();
    assert!(screen.matches("label:step 1 of 3: warm, done").unwrap(), "{:?}", screen.texts());
    assert!(screen.matches("label:step 2 of 3: zero, now").unwrap());
    assert!(screen.matches("label:step 3 of 3: trim, next").unwrap());
    assert_eq!(screen.accessibility_state("label:step 2 of 3: zero, now").unwrap().current, Some(AccessibilityCurrent::Step));
}
