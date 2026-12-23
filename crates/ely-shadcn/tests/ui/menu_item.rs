//! 0115 MenuItem: a press chooses it, a disabled one ignores presses; the shortcut and the note show.

use ely_nsh_shadcn::menu_item;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let chosen = signal(0);
    view()
        .child(menu_item().label("save").shortcut("⌘S").description("to slot 04").on_select(move || chosen.update(|c| *c += 1)))
        .child(menu_item().label("lock").disabled(true).on_select(move || chosen.update(|c| *c += 10)))
        .child(text(move || format!("chosen:{}", chosen.get())))
}

#[test]
fn chooses_unless_disabled() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("⌘S") && app.shows("to slot 04"), "{:?}", app.screen().texts());
    app.press("label:save").unwrap();
    assert!(app.settle(), "the app never settled");
    let _ = app.press("label:lock");
    assert!(app.settle());
    assert!(app.shows("chosen:1"), "{:?}", app.screen().texts());
}
