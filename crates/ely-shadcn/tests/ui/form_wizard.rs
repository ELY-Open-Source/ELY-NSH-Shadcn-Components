//! 0125 FormWizard: next walks the steps, back returns, the last step's button finishes; a step past the last is the last.

use ely_nsh_shadcn::{FormWizardVariant, form_wizard};
use nsh_core::prelude::*;

use crate::{blank_lines, start};

#[component]
fn Probe() -> impl IntoElement {
    let (at, done) = (signal(0_u32), signal(false));
    view()
        .child(
            form_wizard()
                .steps(vec!["id".into(), "net".into(), "cal".into()])
                .next("next")
                .back("back")
                .finish("register")
                .step_label("step {n} of {total}: {name}")
                .child(text("fields"))
                .on_change(move |i: &u32| at.set(*i))
                .on_finish(move || done.set(true)),
        )
        .child(text(move || format!("at:{} done:{}", at.get(), done.get())))
}

#[test]
fn walks_and_finishes() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:step 1 of 3: id").unwrap());
    assert!(!app.screen().enabled("label:back").unwrap());
    for _ in 0..2 {
        app.press("next").unwrap();
        assert!(app.settle(), "the app never settled");
    }
    assert!(app.shows("at:2 done:false"), "{:?}", app.screen().texts());
    app.press("back").unwrap();
    assert!(app.settle());
    app.press("next").unwrap();
    assert!(app.settle());
    app.press("register").unwrap();
    assert!(app.settle());
    assert!(app.shows("at:2 done:true"), "{:?}", app.screen().texts());
}

#[component]
fn Past() -> impl IntoElement {
    let at = signal(9_u32);
    view()
        .child(form_wizard().steps(vec!["id".into(), "cal".into()]).value(9).next("next").back("back").finish("register").step_label("step {n}").variant(FormWizardVariant::Numbered).child(text("fields")).on_change(move |i: &u32| at.set(*i)))
        .child(text(move || format!("at:{}", at.get())))
}

#[test]
fn a_step_past_the_last_is_the_last() {
    let (mut app, _) = start::<Past>();
    assert!(app.shows("register") && app.screen().matches("role:header[cal]").unwrap(), "{:?}", app.screen().texts());
    app.press("back").unwrap();
    assert!(app.settle());
    assert!(app.shows("at:0") && app.screen().matches("role:header[id]").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(form_wizard().steps(vec!["id".into(), "net".into()]).step_label("step {n}").child(text("fields")))
}

#[test]
fn without_labels_there_are_no_buttons() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blank_lines(&app)), (0, 0), "{:?}", app.screen().texts());
}
