//! 0049 NumberField: arrows step the number within its range; the unit key cycles the units.

use ely_nsh_shadcn::{NumberRange, number_field};
use nsh_core::{platform::Os, prelude::*};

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
fn the_unit_key_cycles() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("ms"));
    app.press("label:delay ms").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:0 unit:1"), "{:?}", app.screen().texts());
    assert!(app.shows("s"));
}
