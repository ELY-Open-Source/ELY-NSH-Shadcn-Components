//! 0020 OtpInput: digits fill the cells; the last one completes the code.

use ely_nsh_shadcn::{OtpInputVariant, otp_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let done = signal(String::new());
    view()
        .child(otp_input().label("code").length(4_u32).on_complete(move |c: &String| done.set(c.clone())))
        .child(otp_input().label("pin").length(4_u32).variant(OtpInputVariant::Pin))
        .child(text(move || format!("done:{}", done.get())))
}

#[test]
fn the_last_digit_completes_the_code() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:code", "4x829").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("done:4829"));
}
