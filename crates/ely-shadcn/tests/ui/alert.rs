//! 0081 Alert: screen readers hear an alert; action and dismiss report; on a phone the action stands under the words.

use ely_nsh_shadcn::{AlertVariant, alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let last = signal("none");
    view()
        .child(alert().title("rail fault").body("muted").action("inspect").dismiss("dismiss").on_action(move || last.set("action")).on_dismiss(move || last.set("dismiss")))
        .child(text(move || format!("last:{}", last.get())))
}

#[test]
fn keys_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:alert").unwrap());
    app.press("inspect").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("last:action"), "{:?}", app.screen().texts());
    app.press("label:dismiss").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("last:dismiss"), "{:?}", app.screen().texts());
}

#[component]
fn Plain() -> impl IntoElement {
    view()
        .p(px(24.0))
        .child(alert().title("domain verified").variant(AlertVariant::Success))
        .child(alert().title("failed").body("the build stopped with a message that takes more than one line on a phone").action("logs").variant(AlertVariant::Destructive))
}

#[test]
fn what_is_not_given_is_not_there() {
    let (app, _) = start::<Plain>();
    assert_eq!(app.screen().texts().iter().filter(|t| t.is_empty()).count(), 0, "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:button"), Ok(1));
}

#[test]
fn on_a_phone_the_action_stands_under_the_words() {
    let (app, _) = start::<Plain>();
    let bounds = |s: &str| app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with(s))).map(|n| n.bounds).unwrap();
    let (words, action) = (bounds("the build"), bounds("logs"));
    assert!(action.origin.y >= words.origin.y + words.size.height, "{action:?} {words:?}");
}
