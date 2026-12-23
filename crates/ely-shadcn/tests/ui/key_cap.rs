//! 0011 KeyCap: presses by its legend; at least square.

use ely_nsh_shadcn::{IconGlyph, key_cap};
use nsh_core::prelude::*;

use crate::{frame, start};

#[component]
fn Probe() -> impl IntoElement {
    let pressed = signal(0);
    view()
        .items_start()
        .child(key_cap().label("esc").on_press(move || pressed.update(|n| *n += 1)))
        .child(key_cap().label("cmd").glyph(Some(IconGlyph::Command)))
        .child(text(move || format!("pressed:{}", pressed.get())))
}

#[test]
fn presses_report_and_keys_are_at_least_square() {
    let (mut app, seen) = start::<Probe>();
    app.press("ESC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pressed:1"));
    for legend in ["ESC", "CMD"] {
        let size = frame(&seen, app.screen().press_target(legend).unwrap().unwrap()).size;
        assert!(size.width >= size.height, "{legend}: {size:?}");
    }
}
