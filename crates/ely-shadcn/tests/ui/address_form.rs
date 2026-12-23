//! 0127 AddressForm: typing reports the address in order; a postal code that cannot be one shows the error.

use ely_nsh_shadcn::address_form;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(
            address_form()
                .title("ship")
                .labels(vec!["street".into(), "city".into(), "region".into(), "postal".into(), "country".into()])
                .countries(vec!["japan".into(), "sweden".into()])
                .error("bad code")
                .on_change(move |a: &Vec<String>| sent.set(a.join("|"))),
        )
        .child(text(move || format!("sent:{}", sent.get())))
}

#[test]
fn reports_and_flags_the_postal_code() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:city", "oslo").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("sent:|oslo|||"), "{:?}", app.screen().texts());
    assert!(!app.shows("bad code"));
    app.type_text("label:postal", "!!").unwrap();
    assert!(app.settle());
    assert!(app.shows("bad code"), "{:?}", app.screen().texts());
    assert!(app.screen().accessibility_state("label:postal").unwrap().invalid);
}
