//! 0093 Thumbnail: a press reports; screen readers hear the chosen one's text, or its name without one; no source, no picture.

use ely_nsh_shadcn::{ThumbnailVariant, thumbnail};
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
    assert!(!app.screen().selected("label:take 01").unwrap());
    app.press("label:take 01").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().selected("label:selected: take 01").unwrap());
}

#[component]
fn Pictures() -> impl IntoElement {
    view()
        .child(thumbnail().label("locked").selected(true))
        .child(thumbnail().label("open").src("asset:/gallery/assets/ridge.png").duration("0:42").variant(ThumbnailVariant::Overlay))
}

#[test]
fn only_a_source_makes_a_picture() {
    let (app, _) = start::<Pictures>();
    let pictures = app.screen().layout_nodes().iter().filter(|n| n.kind == nsh_core::ViewKind::Image).count();
    assert_eq!(pictures, 1);
}

#[test]
fn a_chosen_one_without_its_text_reads_its_name() {
    let (app, _) = start::<Pictures>();
    assert!(app.screen().selected("label:locked").unwrap());
    assert!(app.shows("open") && app.shows("0:42"), "the overlay keeps the name and length: {:?}", app.screen().texts());
}
