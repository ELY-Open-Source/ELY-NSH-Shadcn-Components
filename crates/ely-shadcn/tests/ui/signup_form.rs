//! 0129 SignupForm: a bad email and a mismatch show their errors; the key reports only a valid form.

use ely_nsh_shadcn::{SignupFormEvent, signup_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(
            signup_form()
                .title("register")
                .labels(vec!["name".into(), "email".into(), "password".into(), "confirm".into(), "terms".into()])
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
    assert!(app.shows("bad email") && app.shows("differ"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:strength strong").unwrap());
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
