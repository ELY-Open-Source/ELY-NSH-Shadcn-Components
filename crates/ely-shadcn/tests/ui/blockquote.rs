//! 0067 Blockquote: the quotation and who said it show in both looks; without a source no line is left for one.

use ely_nsh_shadcn::{BlockquoteVariant, blockquote};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(blockquote().text("honest measure").cite("lab manual")).child(blockquote().text("second").variant(BlockquoteVariant::Large))
}

#[test]
fn quote_and_source_show() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("honest measure") && app.shows("lab manual") && app.shows("second"), "{:?}", app.screen().texts());
}

#[test]
fn a_quotation_without_a_source_leaves_no_empty_line() {
    let (app, _) = start::<Probe>();
    assert_eq!(app.screen().texts().len(), 3, "{:?}", app.screen().texts());
}
