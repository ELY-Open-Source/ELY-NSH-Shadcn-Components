//! 0093 Thumbnail: a press reports; screen readers hear the chosen template once selected; no source, no picture.

use ely_nsh_shadcn::thumbnail;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let selected = signal(false);
    view().child(thumbnail().label("take 01").duration("3:12").selected(selected).announce("selected: {label}").on_press(move || selected.set(true)))
}

#[test]
fn press_selects() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("3:12"), "{:?}", app.screen().texts());
    app.press("label:take 01").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:selected: take 01").unwrap());
}

#[component]
fn Pictures() -> impl IntoElement {
    view().child(thumbnail().label("locked")).child(thumbnail().label("open").src("asset:/gallery/assets/ridge.png"))
}

#[test]
fn only_a_source_makes_a_picture() {
    let (app, _) = start::<Pictures>();
    let pictures = app.screen().layout_nodes().iter().filter(|n| n.kind == nsh_core::ViewKind::Image).count();
    assert_eq!(pictures, 1);
}
