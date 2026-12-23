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
    view().child(barcode().value("").label("empty")).child(barcode().value("café").label("other letters"))
}

#[test]
fn what_cannot_be_encoded_shows_a_mark() {
    let (app, _) = start::<Wrong>();
    let canvases = app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count();
    assert_eq!(canvases, 4, "each tile has its canvas and the warning mark");
    assert!(!app.shows("café"), "a value without bars is not shown as if it had them: {:?}", app.screen().texts());
}
