//! 0116 Anchor: a press reports it; screen readers hear the jump by its label.

use ely_nsh_shadcn::{AnchorVariant, anchor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let went = signal(false);
    view().child(anchor().label("pinout").jump("jump to {name}").index(2).variant(AnchorVariant::Index).on_press(move || went.set(true))).child(text(move || format!("went:{}", went.get())))
}

#[test]
fn press_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("02") && app.shows("pinout"), "{:?}", app.screen().texts());
    app.press("label:jump to pinout").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("went:true"), "{:?}", app.screen().texts());
}
