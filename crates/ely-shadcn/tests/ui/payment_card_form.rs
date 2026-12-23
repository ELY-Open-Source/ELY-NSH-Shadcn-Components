//! 0130 PaymentCardForm: a failed checksum shows its error, the network is named; the button flags what is missing and reports a valid card.

use ely_nsh_shadcn::{PaymentCardFormEvent, payment_card_form};
use nsh_core::prelude::*;

use crate::{blank_lines, start};

#[component]
fn Probe() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(
            payment_card_form()
                .title("pay")
                .labels(vec!["number".into(), "expiry".into(), "code".into(), "holder".into()])
                .errors(vec!["bad number".into(), "bad expiry".into(), "bad code".into(), "no name".into()])
                .network("network {name}")
                .submit("pay now")
                .on_submit(move |ev: &PaymentCardFormEvent| {
                    let PaymentCardFormEvent::Submit(n, e, c, h) = ev;
                    sent.set(format!("{n}/{e}/{c}/{h}"));
                }),
        )
        .child(text(move || format!("sent:{}", sent.get())))
}

#[test]
fn a_failed_checksum_shows_its_error() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:number", "4242424242424241").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("bad number"), "{:?}", app.screen().texts());
    app.press("pay now").unwrap();
    assert!(app.settle());
    assert!(app.shows("bad expiry") && app.shows("bad code") && app.shows("no name") && app.shows("sent:"), "{:?}", app.screen().texts());
}

#[test]
fn a_valid_card_pays() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:number", "4242424242424242").unwrap();
    app.type_text("label:expiry", "1299").unwrap();
    app.type_text("label:code", "123").unwrap();
    app.type_text("label:holder", "ann").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("pay now").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:4242424242424242/1299/123/ANN"), "{:?}", app.screen().texts());
}

#[test]
fn a_shorter_number_is_whole_for_its_network() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:number", "37").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:network Amex").unwrap(), "{:?}", app.screen().texts());
    app.type_text("label:number", "8282246310005").unwrap();
    app.type_text("label:expiry", "1299").unwrap();
    app.type_text("label:code", "1234").unwrap();
    app.type_text("label:holder", "ann").unwrap();
    assert!(app.settle());
    app.press("pay now").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:378282246310005/1299/1234/ANN"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(payment_card_form().title("pay").labels(vec!["number".into()]))
}

#[test]
fn without_a_label_there_is_no_submit_button() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blank_lines(&app)), (0, 0), "{:?}", app.screen().texts());
}
