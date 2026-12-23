//! 0081 Alert: screen readers hear an alert; action and dismiss report.

use ely_nsh_shadcn::alert;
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
