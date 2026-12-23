//! 0140 ConsentForm: accept waits for the required box; terms that fit count as read; accept reports the optional box.

use ely_nsh_shadcn::consent_form;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            consent_form()
                .title("license")
                .terms(vec!["one term".into()])
                .required("i accept")
                .optional("send logs")
                .accept("accept")
                .decline("decline")
                .hint("scroll to the end")
                .on_accept(move |o: &bool| said.set(format!("accept {o}")))
                .on_decline(move || said.set("decline".into())),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn accepts_after_the_box() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().enabled("text:ACCEPT").unwrap());
    app.press("label:i accept").unwrap();
    app.press("label:send logs").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("ACCEPT").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:accept true"), "{:?}", app.screen().texts());
    app.press("DECLINE").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:decline"));
}
