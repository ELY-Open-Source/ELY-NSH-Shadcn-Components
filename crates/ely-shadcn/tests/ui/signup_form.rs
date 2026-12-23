//! 0129 SignupForm: a bad email and a mismatch show their errors, the strength is said in words; the button reports only a valid form.

use ely_nsh_shadcn::{SignupFormEvent, signup_form};
use nsh_core::prelude::*;

use crate::{blank_lines, start};

#[component]
fn Probe() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(
            signup_form()
                .title("register")
                .labels(vec!["name".into(), "email".into(), "password".into(), "confirm".into(), "terms".into(), "show".into()])
                .strength(vec!["weak".into(), "fair".into(), "strong".into()])
                .strength_label("strength {name}")
                .errors(vec!["differ".into(), "bad email".into()])
                .submit("create")
                .on_submit(move |ev: &SignupFormEvent| {
                    let SignupFormEvent::Submit(n, e, p) = ev;
                    sent.set(format!("{n}/{e}/{p}"));
                }),
        )
        .child(text(move || format!("sent:{}", sent.get())))
}

#[test]
fn validates_then_submits() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:name", "ann").unwrap();
    app.type_text("label:email", "ann").unwrap();
    app.type_text("label:password", "Rack-48v!x").unwrap();
    app.type_text("label:confirm", "Rack").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("bad email") && app.shows("differ") && app.shows("strength strong"), "{:?}", app.screen().texts());
    assert!(!app.screen().enabled("text:create").unwrap());
    app.type_text("label:email", "@ely.io").unwrap();
    app.type_text("label:confirm", "-48v!x").unwrap();
    app.press("label:terms").unwrap();
    assert!(app.settle());
    assert!(!app.shows("differ") && !app.shows("bad email"), "{:?}", app.screen().texts());
    app.press("create").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:ann/ann@ely.io/Rack-48v!x"), "{:?}", app.screen().texts());
}

#[test]
fn return_sends_nothing_until_all_is_right() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:name", "ann").unwrap();
    app.type_text("label:email", "ann@ely.io").unwrap();
    app.type_text("label:password", "Rack-48v!x").unwrap();
    app.type_text("label:confirm", "Rack-48v!x").unwrap();
    app.submit("label:confirm").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:"), "{:?}", app.screen().texts());
    app.press("label:terms").unwrap();
    app.submit("label:confirm").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:ann/ann@ely.io/Rack-48v!x"), "{:?}", app.screen().texts());
}

#[test]
fn an_empty_password_has_no_strength() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().texts().iter().all(|t| !t.starts_with("strength")), "{:?}", app.screen().texts());
    app.type_text("label:password", "abc").unwrap();
    assert!(app.settle());
    assert!(app.shows("strength weak"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(signup_form().title("register").labels(vec![SharedString::default(), SharedString::default(), "password".into(), "confirm".into()]))
}

#[test]
fn what_has_no_words_leaves_no_line_and_no_button() {
    let (mut app, _) = start::<Bare>();
    app.type_text("label:password", "abc").unwrap();
    app.type_text("label:confirm", "x").unwrap();
    assert!(app.settle());
    assert_eq!((app.screen().count("role:button").unwrap(), blank_lines(&app)), (0, 0), "{:?}", app.screen().texts());
}
