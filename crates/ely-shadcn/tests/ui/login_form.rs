//! 0128 LoginForm: the button reports email, password and stay-signed-in; the link reports; a failure shows; nothing is typed or sent twice while signing in.

use ely_nsh_shadcn::{LoginFormEvent, login_form};
use nsh_core::prelude::*;

use crate::{LONG_LABEL, blanks, frame, start};

#[component]
fn Probe() -> impl IntoElement {
    let (sent, forgot) = (signal(String::new()), signal(false));
    view()
        .child(
            login_form()
                .title("sign in")
                .description("to your account")
                .labels(vec!["user".into(), "password".into(), "keep".into(), "forgot".into(), "show".into()])
                .submit("enter")
                .error("denied")
                .on_submit(move |e: &LoginFormEvent| {
                    if let LoginFormEvent::Submit(u, p, r) = e {
                        sent.set(format!("{u}/{p}/{r}"));
                    }
                })
                .on_forgot(move || forgot.set(true)),
        )
        .child(text(move || format!("sent:{} forgot:{}", sent.get(), forgot.get())))
}

#[test]
fn signs_in_and_reports_the_link() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("to your account") && app.shows("denied") && app.screen().matches("role:alert").unwrap(), "{:?}", app.screen().texts());
    app.type_text("label:user", "op").unwrap();
    app.type_text("label:password", "pw").unwrap();
    app.press("label:keep").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("enter").unwrap();
    assert!(app.settle());
    app.press("label:forgot").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:op/pw/true forgot:true"), "{:?}", app.screen().texts());
}

#[test]
fn return_signs_in() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:user", "op").unwrap();
    app.type_text("label:password", "pw").unwrap();
    app.submit("label:password").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:op/pw/false forgot:false"), "{:?}", app.screen().texts());
}

#[test]
fn the_link_keeps_clear_of_the_password() {
    let (app, seen) = start::<Probe>();
    let link = frame(&seen, app.screen().press_target("label:forgot").unwrap().unwrap()).size;
    assert!(link.width >= px(44.0) && link.height >= px(44.0), "{link:?}");
    let at = |selector: &str| app.screen().layout(selector).unwrap().unwrap().bounds;
    let (link, password) = (at("label:forgot"), at("label:password"));
    assert!(link.origin.y + link.size.height <= password.origin.y, "{link:?} {password:?}");
}

#[component]
fn Busy() -> impl IntoElement {
    view().child(login_form().title("sign in").labels(vec!["user".into(), "password".into(), "keep".into(), "forgot".into(), "show".into()]).submit("enter").loading(true))
}

#[test]
fn signing_in_takes_no_input() {
    let (app, _) = start::<Busy>();
    for control in ["label:keep", "label:enter"] {
        assert!(!app.screen().enabled(control).unwrap(), "{control} takes presses while signing in");
    }
    assert!(app.screen().accessibility_state("label:enter").unwrap().busy);
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(login_form().title("sign in").labels(vec!["user".into()]))
}

#[test]
fn without_a_label_there_is_no_submit_button() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blanks(&app)), (0, 0), "{:?}", app.screen().texts());
}

#[component]
fn Crowded() -> impl IntoElement {
    view().child(login_form().title("sign in").labels(vec!["user".into(), LONG_LABEL.into(), "keep".into(), "forgot".into(), "show".into()]).submit("enter"))
}

#[test]
fn the_link_keeps_clear_of_a_long_label() {
    let (app, _) = start::<Crowded>();
    let nodes = app.screen().layout_nodes();
    let at = |words: &str| nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == words)).unwrap().bounds;
    let (label, link) = (at(LONG_LABEL), at("forgot"));
    let apart = label.origin.x + label.size.width <= link.origin.x || label.origin.y + label.size.height <= link.origin.y;
    assert!(apart, "{label:?} {link:?}");
}
