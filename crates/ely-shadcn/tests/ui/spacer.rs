//! 0102 Spacer: it takes the room between its neighbors, and more than none when they fill the row; its line runs across that room.

use ely_nsh_shadcn::{Size, SpacerVariant, button, spacer, tokens::stroke};
use nsh_core::prelude::*;

use crate::{frame, start};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(view().w(px(300.0)).flex_row().child(button().label("a").size(Size::Small)).child(spacer()).child(button().label("b").size(Size::Small)))
        .child(view().flex_row().self_start().child(button().label("c")).child(spacer().size(Size::Large).variant(SpacerVariant::Line)).child(button().label("d")))
        .child(view().w(px(300.0)).flex_row().child(text("name")).child(spacer().variant(SpacerVariant::Line)).child(text("value")))
}

#[test]
fn pushes_neighbours_apart() {
    let (app, seen) = start::<Probe>();
    let b = frame(&seen, app.screen().press_target("b").unwrap().unwrap());
    assert_eq!(b.origin.x + b.size.width, px(300.0), "{b:?}");
}

#[test]
fn keeps_its_least_room_in_a_full_row() {
    let (app, seen) = start::<Probe>();
    let at = |label: &str| frame(&seen, app.screen().press_target(label).unwrap().unwrap());
    assert!(at("d").origin.x - (at("c").origin.x + at("c").size.width) >= px(16.0));
}

#[test]
fn the_line_leads_from_name_to_value() {
    let (app, _) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let word = |word: &str| nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == word)).unwrap().bounds;
    let line = nodes.iter().filter(|n| n.bounds.size.height == stroke::BORDER).map(|n| n.bounds).max_by(|a, b| a.size.width.0.total_cmp(&b.size.width.0)).unwrap();
    assert!(line.origin.x > word("name").origin.x + word("name").size.width && line.origin.x + line.size.width < word("value").origin.x, "{line:?}");
}
