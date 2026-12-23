//! 0049 NumberField: arrows step the number within its range; the unit button goes through the units.

use ely_nsh_shadcn::{NumberRange, number_field};
use nsh_core::{ViewKind, platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (value, unit) = (signal(0.0_f64), signal(0_u32));
    let mut range = NumberRange::default();
    range.min = 1.0;
    range.max = 3.0;
    view()
        .child(number_field().label("lanes").value(2.0).range(range).on_change(move |v: &f64| value.set(*v)))
        .child(number_field().label("delay").units(vec!["ms".into(), "s".into()]).variant(ely_nsh_shadcn::NumberFieldVariant::Unit).on_unit(move |i: &u32| unit.set(*i)))
        .child(text(move || format!("value:{} unit:{}", value.get(), unit.get())))
}

#[test]
fn arrows_step_within_the_range() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:3 unit:0"), "{:?}", app.screen().texts());
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:3 unit:0"), "{:?}", app.screen().texts());
}

#[test]
fn the_unit_button_goes_through_the_units() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("ms"));
    app.press("label:delay ms").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:0 unit:1"), "{:?}", app.screen().texts());
    assert!(app.shows("s"));
}

#[test]
fn both_chevrons_fit_in_the_box() {
    let (app, _) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let field = nodes.iter().find(|n| n.id == app.screen().id("label:lanes").unwrap()).unwrap().bounds;
    let inside = |b: Bounds<Points>| b.origin.y >= field.origin.y && b.origin.y + b.size.height <= field.origin.y + field.size.height;
    assert_eq!(nodes.iter().filter(|n| n.kind == ViewKind::Canvas && inside(n.bounds)).count(), 2);
}
