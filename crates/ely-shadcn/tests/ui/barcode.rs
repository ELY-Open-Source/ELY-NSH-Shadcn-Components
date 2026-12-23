//! 0095 Barcode: the value shows under the bars unless compact; screen readers hear the label, else the value; nothing to encode shows a warning mark.

use ely_nsh_shadcn::{BarcodeVariant, barcode};
use nsh_core::{ViewKind, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(barcode().value("ELY01-0491").label("serial")).child(barcode().value("ELY02").variant(BarcodeVariant::Compact))
}

#[test]
fn shows_the_value() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ELY01-0491") && !app.shows("ELY02"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:image[serial]").unwrap());
    assert!(app.screen().matches("role:image[ELY02]").unwrap());
}

#[component]
fn Wrong() -> impl IntoElement {
    view().child(barcode().value("").label("empty")).child(barcode().value("café").label("other letters")).child(barcode().value("AŹB").label("a control character"))
}

#[test]
fn what_cannot_be_encoded_shows_a_mark() {
    let (app, _) = start::<Wrong>();
    let canvases = app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count();
    assert_eq!(canvases, 6, "each tile has its canvas and the warning mark");
    assert!(!app.shows("café") && !app.shows("AŹB"), "a value without bars is not shown as if it had them: {:?}", app.screen().texts());
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(160.0)).child(barcode().value("INV-2026-0042"))
}

#[test]
fn bars_thinner_than_a_pixel_show_a_mark() {
    let (mut app, _) = start::<Narrow>();
    for (ratio, canvases, value) in [(1.0, 2, false), (2.0, 1, true)] {
        app.set_environment("another screen", |e| e.pixel_ratio = ratio).unwrap();
        assert!(app.settle(), "the app never settled");
        assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count(), canvases, "at {ratio}x");
        assert_eq!(app.shows("INV-2026-0042"), value, "at {ratio}x");
    }
}