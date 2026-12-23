//! 0273 TypingIndicator: one, two and many writers each get their sentence.

use ely_nsh_shadcn::typing_indicator;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let labels = || vec!["{name} is typing".into(), "{a} and {b} are typing".into(), "{n} typing".into()];
    view()
        .child(typing_indicator().names(vec!["ada".into()]).labels(labels()))
        .child(typing_indicator().names(vec!["ada".into(), "bo".into()]).labels(labels()))
        .child(typing_indicator().names(vec!["ada".into(), "bo".into(), "cy".into()]).labels(labels()))
}

#[test]
fn says_who_is_writing() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:ada is typing").unwrap());
    assert!(app.screen().matches("label:ada and bo are typing").unwrap());
    assert!(app.screen().matches("label:3 typing").unwrap());
}
