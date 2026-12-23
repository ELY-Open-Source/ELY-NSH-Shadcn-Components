//! 0070 NumberDisplay: screen readers hear the formatted number; a new value reaches the label.

use ely_nsh_shadcn::{NumberDisplayVariant, number_display};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(-3.5);
    view()
        .child(number_display().value(value).decimals(1).label("bus").unit("dbfs").variant(NumberDisplayVariant::Delta))
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || value.set(12.0)))
}

#[test]
fn the_label_follows_the_value() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:bus -3.5 dbfs").unwrap(), "{:?}", app.screen().texts());
    app.press("raise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:bus +12.0 dbfs").unwrap(), "{:?}", app.screen().texts());
}
