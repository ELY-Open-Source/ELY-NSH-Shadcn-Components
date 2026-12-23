//! 0072 MonoReadout: the reading shows over its ghost segments; screen readers hear only the reading.

use ely_nsh_shadcn::{MonoReadoutVariant, mono_readout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(mono_readout().label("carrier").value("440.00").unit("hz").places(7))
}

#[test]
fn reading_over_ghost() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("440.00") && app.shows("88888.88"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:carrier 440.00 hz").unwrap());
}

#[component]
fn Frame() -> impl IntoElement {
    view().child(mono_readout().label("rail").value("12.00").places(4).variant(MonoReadoutVariant::Frame))
}

#[test]
fn ghost_is_unlit() {
    let (app, _) = start::<Frame>();
    let screen = app.screen();
    let (lit, ghost) = (screen.span_style("text:12.00").unwrap().color, screen.span_style("text:88.88 >> nth=0").unwrap().color);
    assert_ne!(ghost, lit, "the ghost reads as lit digits");
}
