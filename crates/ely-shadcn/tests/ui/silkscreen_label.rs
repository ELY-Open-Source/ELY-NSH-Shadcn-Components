//! 0358 SilkscreenLabel: the legend is read as text.

use ely_nsh_shadcn::{SilkscreenLabelVariant, silkscreen_label};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(silkscreen_label().text("FILTER BUS").variant(SilkscreenLabelVariant::Bracket))
}

#[test]
fn it_reads_the_legend() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("FILTER BUS"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:FILTER BUS").unwrap());
}
