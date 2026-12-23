//! 0128 LoginForm: the key reports id, password and keep-signed-in; the link reports; a failure shows.

use ely_nsh_shadcn::{LoginFormEvent, login_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (sent, forgot) = (signal(String::new()), signal(false));
    view()
        .child(
            login_form()
                .title("sign in")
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
    assert!(app.shows("denied"));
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
