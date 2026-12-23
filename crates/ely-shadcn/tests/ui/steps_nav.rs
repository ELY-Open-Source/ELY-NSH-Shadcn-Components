//! 0172 StepsNav: a finished step can be revisited; one ahead cannot; past the last step all are finished.

use ely_nsh_shadcn::{StepsNavVariant, steps_nav};
use nsh_core::{AccessibilityCurrent, prelude::*};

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

#[test]
fn the_current_step_is_said_to_be_it() {
    let (app, _) = start::<Probe>();
    let state = |label: &str| app.screen().accessibility_state(&format!("label:{label}")).unwrap();
    assert_eq!(state("step 2 of 3: clock").current, Some(AccessibilityCurrent::Step));
    assert_eq!(state("step 1 of 3: power, done").current, None);
}

#[component]
fn Finished() -> impl IntoElement {
    view()
        .child(steps_nav().label("done").steps(vec!["power".into(), "clock".into()]).descriptions(vec!["first".into(), "second".into()]).current(2).done("{step} done"))
        .child(steps_nav().label("row").steps(vec!["load".into(), "run".into()]).descriptions(vec!["third".into(), "fourth".into()]).variant(StepsNavVariant::Row))
        .child(steps_nav().label("none"))
}

#[test]
fn past_the_last_all_are_finished_and_a_row_describes_the_current_one() {
    let (app, _) = start::<Finished>();
    for step in ["power done", "clock done"] {
        assert!(app.screen().enabled(&format!("label:{step}")).unwrap(), "{step} is finished");
    }
    assert!(app.shows("third") && !app.shows("fourth"), "{:?}", app.screen().texts());
}
