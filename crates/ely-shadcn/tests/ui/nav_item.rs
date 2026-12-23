//! 0114 NavItem: a press reports it; the count is announced by its label; the glyph is optional.

use ely_nsh_shadcn::nav_item;
use nsh_core::{ViewKind, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let went = signal(false);
    view().child(nav_item().label("meters").count(3).count_label("{n} alerts").on_press(move || went.set(true))).child(text(move || format!("went:{}", went.get())))
}

#[test]
fn press_reports_and_count_is_named() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:3 alerts").unwrap(), "{:?}", app.screen().texts());
    app.press("label:meters").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("went:true"), "{:?}", app.screen().texts());
}

#[component]
fn Plain() -> impl IntoElement {
    nav_item().label("meters")
}

#[test]
fn a_row_without_a_glyph_draws_none() {
    let (app, _) = start::<Plain>();
    assert!(app.screen().layout_nodes().iter().all(|n| n.kind != ViewKind::Canvas));
}
