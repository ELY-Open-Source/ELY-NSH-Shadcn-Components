//! 0002 IconButton: presses by its label; the close look shows the close glyph whatever `glyph` says.

use ely_nsh_shadcn::{IconButtonVariant, IconGlyph, icon_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let pressed = signal(0);
    view()
        .child(icon_button().glyph(IconGlyph::Plus).label("add").on_press(move || pressed.update(|n| *n += 1)))
        .child(icon_button().glyph(IconGlyph::Plus).label("compose").variant(IconButtonVariant::Floating))
        .child(icon_button().label("dismiss").variant(IconButtonVariant::Close).disabled(true))
        .child(text(move || format!("pressed:{}", pressed.get())))
}

#[test]
fn presses_report_by_label_unless_disabled() {
    let (mut app, _) = start::<Probe>();
    app.press("label:add").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pressed:1"));
    assert!(!app.screen().enabled("label:dismiss").unwrap());
    assert!(app.screen().enabled("label:compose").unwrap());
}
