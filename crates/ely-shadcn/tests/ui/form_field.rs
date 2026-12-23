//! 0122 FormField: the label names the group, the marker shows, an error replaces the hint and is read out; an inline label folds over its control on phones.

use ely_nsh_shadcn::{FormFieldVariant, form_field, tokens::size::TOUCH_MIN};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(form_field().label("serial").hint("on the plate").marker("required").required(true).child(text("control")))
        .child(form_field().label("rate").hint("clock").error("not supported").child(text("other")))
}

#[test]
fn hint_marker_and_error() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("role:group[serial]").unwrap());
    assert!(app.shows("required") && app.shows("*") && app.shows("on the plate") && app.shows("control"), "{:?}", app.screen().texts());
    assert!(app.shows("not supported") && !app.shows("clock"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:rate, not supported").unwrap());
    assert!(app.screen().matches("role:alert[not supported]").unwrap());
}

#[component]
fn Inline() -> impl IntoElement {
    let control = view().h(TOUCH_MIN).justify_center().child(text("beside"));
    view()
        .child(form_field().label("narrow").variant(FormFieldVariant::Inline).child(text("under")))
        .child(scroll().horizontal().child(view().w(px(500.0)).child(form_field().label("wide").hint("help").variant(FormFieldVariant::Inline).child(control))))
}

#[test]
fn an_inline_label_stands_level_with_its_control_or_over_it_where_there_is_no_room() {
    let (app, _) = start::<Inline>();
    let at = |words: &str| app.screen().layout(&format!("text:{words}")).unwrap().unwrap().bounds;
    assert!(at("under").origin.y >= at("narrow").origin.y + at("narrow").size.height, "{:?} {:?}", at("narrow"), at("under"));
    let (label, control) = (at("wide"), at("beside"));
    assert!(control.origin.x >= label.origin.x + label.size.width, "{label:?} {control:?}");
    let middle = |b: Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!((middle(label) - middle(control)).abs() < 1.0, "the hint moves the label off its control: {label:?} {control:?}");
}
