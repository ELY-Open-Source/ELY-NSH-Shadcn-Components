//! 0358 SilkscreenLabel: the words are read as text.

use ely_nsh_shadcn::{SilkscreenLabelVariant, silkscreen_label};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(silkscreen_label().text("Filter bus").variant(SilkscreenLabelVariant::Bracket))
}

#[test]
fn it_reads_the_words() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Filter bus"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:Filter bus").unwrap());
}
