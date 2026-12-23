//! 0103 Divider: a labelled rule reads as a section header, a plain one is nothing to screen readers; a long label leaves room for the rule.

use ely_nsh_shadcn::{DividerVariant, divider, tokens::stroke};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(divider().label("aux bus")).child(divider())
}

#[test]
fn label_is_a_header() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("aux bus"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:header[aux bus]").unwrap());
    assert_eq!(app.screen().count("role:header"), Ok(1));
}

#[component]
fn Shapes() -> impl IntoElement {
    view()
        .w(px(200.0))
        .child(divider().label("every way there is to go on from here"))
        .child(view().flex_row().h(px(40.0)).child(text("a")).child(divider().variant(DividerVariant::Vertical)).child(text("b")))
}

#[test]
fn rules_keep_their_room() {
    let (app, _) = start::<Shapes>();
    let nodes = app.screen().layout_nodes();
    let across: Vec<_> = nodes.iter().filter(|n| n.bounds.size.height == stroke::BORDER).map(|n| n.bounds.size.width).collect();
    assert_eq!(across, [px(16.0), px(16.0)], "a rule on each side of the label");
    let down: Vec<_> = nodes.iter().filter(|n| n.bounds.size.width == stroke::BORDER).map(|n| n.bounds.size.height).collect();
    assert_eq!(down, [px(40.0)], "a rule as high as its row");
}
