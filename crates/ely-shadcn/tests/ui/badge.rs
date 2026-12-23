//! 0073 Badge: screen readers hear the announcement in place of the label; it stands in the middle of a row.

use ely_nsh_shadcn::badge;
use nsh_core::prelude::*;

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(badge().label("12").announce("12 alerts"))
        .child(badge().label("new"))
        .child(view().flex_row().items_center().h(px(60.0)).child(badge().label("middle")))
}

#[test]
fn announcement_replaces_the_label() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:12 alerts").unwrap());
    assert!(app.screen().matches("label:new").unwrap());
    assert!(app.shows("new"), "{:?}", app.screen().texts());
}

#[test]
fn it_hugs_its_word_in_a_column_and_centers_in_a_row() {
    let (app, _) = start::<Probe>();
    let bounds = |label: &str| app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds;
    assert!(bounds("new").size.width.0 < 80.0, "{:?}", bounds("new"));
    let (row, pill) = (bounds("new"), bounds("middle"));
    let above = pill.origin.y.0 - (row.origin.y.0 + row.size.height.0);
    assert!((above - (60.0 - pill.size.height.0) / 2.0).abs() < 1.0, "{pill:?} is off the middle of its row");
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(badge().label(LONG_LABEL))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}
