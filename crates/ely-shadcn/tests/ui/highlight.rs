//! 0069 Highlight: the paragraph keeps its words whole while matches are marked.

use ely_nsh_shadcn::highlight;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(highlight().text("Clock to bus, then clock sync.").query("clock"))
}

#[test]
fn the_paragraph_reads_whole() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("Clock to bus, then clock sync."), "{:?}", app.screen().texts());
}
