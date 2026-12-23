//! 0067 Blockquote: the quotation and its source show in both looks.

use ely_nsh_shadcn::{BlockquoteVariant, blockquote};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(blockquote().text("honest measure").cite("lab manual")).child(blockquote().text("second").variant(BlockquoteVariant::Mark))
}

#[test]
fn quote_and_source_show() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("honest measure") && app.shows("LAB MANUAL") && app.shows("second"), "{:?}", app.screen().texts());
}
