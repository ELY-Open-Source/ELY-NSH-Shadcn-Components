//! 0127 AddressForm: typing reports the address in order; a postal code that cannot be one shows the error; the pairs stack on phones.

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

#[test]
fn a_chosen_country_is_reported() {
    let (mut app, _) = start::<Probe>();
    app.press("label:country").unwrap();
    assert!(app.settle());
    app.press("label:sweden").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:||||sweden"), "{:?}", app.screen().texts());
}

#[test]
fn the_pairs_stack_on_a_phone() {
    let (app, _) = start::<Probe>();
    let at = |label: &str| app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds;
    assert_eq!(at("city").origin.x, at("region").origin.x);
    assert!(at("region").origin.y >= at("city").origin.y + at("city").size.height, "{:?} {:?}", at("city"), at("region"));
}
