//! 0098 Stack: the row look's gap follows its size; the fold look stacks on a phone and never outgrows its container; the grid look keeps its columns.

use ely_nsh_shadcn::{Size, StackVariant, button, stack};
use nsh_core::prelude::*;

use crate::{frame, start};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(stack().variant(StackVariant::Row).size(Size::Small).child(button().label("a")).child(button().label("b")))
        .child(stack().variant(StackVariant::Row).size(Size::Large).child(button().label("c")).child(button().label("d")))
        .child(stack().child(button().label("e")).child(button().label("f")))
        .child(stack().variant(StackVariant::Grid).columns(2).child(button().label("g")).child(button().label("h")))
}

#[test]
fn looks_lay_children_out() {
    let (app, seen) = start::<Probe>();
    let at = |label: &str| frame(&seen, app.screen().press_target(label).unwrap().unwrap());
    let gap = |left: &str, right: &str| {
        let (a, b) = (at(left), at(right));
        assert_eq!(a.origin.y, b.origin.y, "{left} and {right} are not in a row");
        b.origin.x - (a.origin.x + a.size.width)
    };
    assert_eq!(gap("a", "b"), px(4.0));
    assert_eq!(gap("c", "d"), px(16.0));
    assert!(at("f").origin.y > at("e").origin.y, "the fold look did not stack on a 390 pt screen");
    assert_eq!(at("g").origin.y, at("h").origin.y, "the grid look lost its columns");
}

#[component]
fn NarrowCards() -> impl IntoElement {
    view().px(ely_nsh_shadcn::tokens::space::S8).child(
        stack()
            .variant(StackVariant::Grid)
            .columns(3)
            .child(ely_nsh_shadcn::card().title("production"))
            .child(ely_nsh_shadcn::card().title("staging"))
            .child(ely_nsh_shadcn::card().title("preview")),
    )
}

#[test]
fn three_column_grid_folds_on_narrow_phone_for_wide_cards() {
    let (app, _) = start::<NarrowCards>();
    assert!(app.shows("production") && app.shows("staging") && app.shows("preview"), "{:?}", app.screen().texts());
}

#[component]
fn Tight() -> impl IntoElement {
    view().w(px(200.0)).child(stack().child(button().label("e")).child(button().label("f")))
}

#[test]
fn a_fold_narrower_than_a_cell_keeps_to_its_container() {
    let (app, seen) = start::<Tight>();
    for label in ["e", "f"] {
        let at = frame(&seen, app.screen().press_target(label).unwrap().unwrap());
        assert_eq!(at.size.width, px(200.0), "{label}: {at:?}");
    }
}
