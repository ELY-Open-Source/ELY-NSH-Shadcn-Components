//! 0020 OtpInput: characters fill the slots, the last one completes the code; letters come in capitals; a rejected code shows its error.

use ely_nsh_shadcn::{OtpInputVariant, otp_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (done, code) = (signal(String::new()), signal(String::new()));
    view()
        .child(otp_input().label("code").length(4_u32).on_complete(move |c: &String| done.set(c.clone())))
        .child(otp_input().label("pin").length(4_u32).variant(OtpInputVariant::Pin))
        .child(otp_input().label("invite").length(8_u32).variant(OtpInputVariant::Letters).on_change(move |c: &String| code.set(c.clone())))
        .child(text(move || format!("done:{} code:{}", done.get(), code.get())))
}

#[test]
fn the_last_digit_completes_the_code() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:code", "4x829").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("done:4829 code:"), "{:?}", app.screen().texts());
}

#[test]
fn letters_come_in_capitals_and_a_pin_is_hidden() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:invite", "k7q").unwrap();
    app.type_text("label:pin", "48").unwrap();
    assert!(app.settle());
    assert!(app.shows("done: code:K7Q"), "{:?}", app.screen().texts());
    assert!(app.shows("\u{2022}") && !app.shows("8"), "{:?}", app.screen().texts());
}

#[component]
fn Rejected() -> impl IntoElement {
    view().w(px(288.0)).child(otp_input().label("code").value("482901").hint("too old").invalid(true))
}

#[test]
fn a_rejected_code_shows_its_error_within_a_narrow_phone() {
    let (app, _) = start::<Rejected>();
    assert!(app.shows("too old") && app.shows("4"), "{:?}", app.screen().texts());
    let past = app.screen().layout_nodes().into_iter().filter(|n| n.bounds.origin.x.0 + n.bounds.size.width.0 > 288.5).count();
    assert_eq!(past, 0, "the slots spill out of 288 pt");
}

#[test]
fn a_character_is_set_in_the_type_of_a_field() {
    let (app, _) = start::<Rejected>();
    let nodes = app.screen().layout_nodes();
    let style = nodes.iter().filter_map(|n| n.text.as_ref()).find(|t| t.text.text == "4").unwrap().text.spans[0].style.clone();
    assert_eq!(style.font_size, ely_nsh_shadcn::tokens::text::INPUT.size);
}
