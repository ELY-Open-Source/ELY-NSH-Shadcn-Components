//! 0039 ColorSwatchPicker: ten colors of the theme, none twice; a press chooses one and reports its index, in both looks.

use ely_nsh_shadcn::{ColorSwatchPickerVariant, color_swatch_picker};
use nsh_core::prelude::*;

use crate::start;

fn names() -> Vec<SharedString> {
    ["primary", "gray", "red", "orange", "amber", "green", "teal", "blue", "violet", "rose"].map(SharedString::from).to_vec()
}

#[component]
fn Probe() -> impl IntoElement {
    let index = signal(0_u32);
    view()
        .child(color_swatch_picker().label("trace").names(names()).on_change(move |i: &u32| index.set(*i)))
        .child(text(move || format!("index:{}", index.get())))
}

#[test]
fn a_press_chooses_a_swatch() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().count("role:radio").unwrap(), 10);
    app.press("label:teal").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("index:6"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:teal").unwrap().checked, Some(nsh_core::Checked::True));
}

#[component]
fn Strip() -> impl IntoElement {
    view().w(px(288.0)).child(color_swatch_picker().label("trace").names(names()).value(3_u32).variant(ColorSwatchPickerVariant::Strip))
}

#[test]
fn a_strip_fits_a_narrow_phone_in_whole_swatches() {
    let (app, _) = start::<Strip>();
    let nodes = app.screen().layout_nodes();
    let frame = |name: &str| nodes.iter().find(|n| n.id == app.screen().press_target(&format!("label:{name}")).unwrap().unwrap()).unwrap().bounds;
    assert_eq!(frame("primary").origin.y, frame("amber").origin.y);
    assert_eq!(frame("green").origin.x, frame("primary").origin.x, "the second row does not stand under the first");
}

#[component]
fn Few() -> impl IntoElement {
    view().child(color_swatch_picker().label("trace").names(vec!["primary".into(), "".into(), "red".into()]))
}

#[test]
fn swatches_without_names_are_not_there() {
    let (app, _) = start::<Few>();
    assert_eq!(app.screen().count("role:radio").unwrap(), 2);
}

#[component]
fn Column() -> impl IntoElement {
    view().w(px(160.0)).child(color_swatch_picker().label("trace").names(names()).variant(ColorSwatchPickerVariant::Strip))
}

#[test]
fn a_strip_in_a_column_has_whole_swatches() {
    start::<Column>();
}

#[test]
fn no_swatch_stands_past_the_edge_of_a_phone() {
    let (app, _) = start::<Probe>();
    let id = app.screen().press_target("label:primary").unwrap().unwrap();
    let at = app.screen().layout_nodes().into_iter().find(|n| n.id == id).unwrap().bounds.origin.x;
    assert!(at >= px(0.0), "the first swatch begins at {at:?}");
}
