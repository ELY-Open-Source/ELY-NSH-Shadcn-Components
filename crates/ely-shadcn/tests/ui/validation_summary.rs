//! 0126 ValidationSummary: an alert counts the errors; a press on one reports its index, also when two read the same; without errors nothing shows.

use ely_nsh_shadcn::validation_summary;
use nsh_core::prelude::*;

use crate::{blanks, start};

#[component]
fn Probe() -> impl IntoElement {
    let went = signal(-1_i64);
    view()
        .child(
            validation_summary()
                .heading("{n} errors")
                .items(vec!["serial is wrong".into(), "rate is wrong".into()])
                .fields(vec!["serial".into(), "rate".into()])
                .label("summary")
                .jump("go to {field}")
                .on_jump(move |i: &u32| went.set(*i as i64)),
        )
        .child(text(move || format!("went:{}", went.get())))
}

#[test]
fn counts_and_jumps() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:alert[summary]").unwrap());
    assert!(app.shows("2 errors"), "{:?}", app.screen().texts());
    app.press("label:go to rate").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("went:1"), "{:?}", app.screen().texts());
}

#[component]
fn Same() -> impl IntoElement {
    let (went, errors) = (signal(-1_i64), signal(vec![SharedString::from("is required"), "is required".into()]));
    view()
        .child(validation_summary().heading("{n} errors").items(errors).fields(vec!["serial".into()]).label("summary").jump("go to {field}").on_jump(move |i: &u32| went.set(*i as i64)))
        .child(text("fix").focusable(false).on_press(move || errors.set(vec![])).p(px(16.0)))
        .child(text(move || format!("went:{}", went.get())))
}

#[test]
fn equal_errors_stay_apart_and_none_shows_nothing() {
    let (mut app, _) = start::<Same>();
    app.press("label:go to is required").unwrap();
    assert!(app.settle());
    assert!(app.shows("went:1"), "{:?}", app.screen().texts());
    app.press("text:fix").unwrap();
    assert!(app.settle());
    assert!(!app.screen().matches("role:alert").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(validation_summary().items(vec!["is wrong".into()]).label("summary"))
}

#[test]
fn without_a_heading_the_errors_stand_alone() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blanks(&app)), (0, 0), "{:?}", app.screen().texts());
}
