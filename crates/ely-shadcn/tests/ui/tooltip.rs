//! 0080 Tooltip: a press pins the hint, a second press lets it go.

use ely_nsh_shadcn::tooltip;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let pinned = signal(false);
    view().child(tooltip().label("pad").text("attenuate by 20 dB").on_pin(move |p: &bool| pinned.set(*p))).child(text(move || format!("pinned:{}", pinned.get())))
}

#[test]
fn press_pins_the_hint() {
    let (mut app, _) = start::<Probe>();
    app.press("label:pad").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pinned:true") && app.shows("attenuate by 20 dB"), "{:?}", app.screen().texts());
    app.press("label:pad").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pinned:false"), "{:?}", app.screen().texts());
}
