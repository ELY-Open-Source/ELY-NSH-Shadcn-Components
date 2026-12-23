//! 0062 Caption: the figure's number and the line show in both looks, a note behind a mark; a word too wide to sit beside the number moves the line under it.

use ely_nsh_shadcn::{CaptionVariant, caption};
use nsh_core::{ViewKind, prelude::*};

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(view().flex_row().child(caption().text("response").index("fig. 4")))
        .child(caption().text("leader").variant(CaptionVariant::Note))
        .child(view().w(px(80.0)).child(caption().text("Vermilion Helm").index("new")))
}

#[test]
fn both_looks_show_their_lines() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("response") && app.shows("fig. 4") && app.shows("leader"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count(), 1, "only the note has a mark");
}

#[test]
fn a_line_sits_beside_its_number_until_a_word_would_not_fit() {
    let (app, _) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let top = |s: &str| nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == s)).map(|n| n.bounds.origin.y).unwrap_or_else(|| panic!("no {s:?}"));
    assert_eq!(top("fig. 4"), top("response"));
    assert!(top("Vermilion Helm") > top("new"), "{} {}", top("Vermilion Helm").0, top("new").0);
    let width = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Vermilion Helm")).map(|n| n.bounds.size.width.0).unwrap();
    assert!(width <= 80.0, "{width}");
}

#[component]
fn Long() -> impl IntoElement {
    view().child(view().w(px(80.0)).child(caption().text("Supercalifragilistic").index("new")))
}

#[test]
fn a_word_wider_than_the_column_stays_in_it() {
    let app = start_desktop::<Long>();
    let width = app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Supercalifragilistic")).map(|n| n.bounds.size.width.0).unwrap();
    assert!(width <= 80.0, "{width}");
}
