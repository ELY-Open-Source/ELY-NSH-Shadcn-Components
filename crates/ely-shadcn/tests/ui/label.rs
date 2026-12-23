//! 0061 Label: the unit and the required tag show and join the name screen readers hear; a long name wraps.

use ely_nsh_shadcn::{label, tokens::opacity};
use nsh_core::prelude::*;

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let needed = signal(SharedString::from("required"));
    view()
        .child(label().text("gain").note("db").required(needed))
        .child(label().text("locked").disabled(true))
        .child(ely_nsh_shadcn::button().label("optional").on_press(move || needed.set("".into())))
}

#[test]
fn the_tag_joins_the_label() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("gain") && app.shows("db") && app.shows("required"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:gain db required").unwrap());
    app.press("optional").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:gain db").unwrap() && !app.shows("required"), "{:?}", app.screen().texts());
}

#[test]
fn a_locked_field_fades_its_label() {
    let (app, _) = start::<Probe>();
    assert_eq!(app.screen().view_style("label:locked").unwrap().unwrap().opacity, opacity::DISABLED);
}

#[component]
fn Long() -> impl IntoElement {
    view().w(px(180.0)).child(label().text("Maximum number of concurrent builds").note("per team").required("Required"))
}

#[test]
fn a_long_name_wraps_beside_its_tag() {
    let (app, _) = start::<Long>();
    let bounds = |s: &str| app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == s)).map(|n| n.bounds).unwrap();
    let tag = bounds("Required");
    assert!(tag.origin.x.0 + tag.size.width.0 <= 180.5, "{tag:?}");
    assert!(bounds("Maximum number of concurrent builds").size.height.0 > 30.0);
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(label().text("Builds").note(LONG_LABEL).required("Required"))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}
