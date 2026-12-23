//! 0070 NumberDisplay: screen readers hear the formatted number; a new value reaches the label; a change has a sign and an arrow, unless it rounds to nothing.

use ely_nsh_shadcn::{NumberDisplayVariant, number_display};
use nsh_core::{ViewKind, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(-3.5);
    view()
        .child(number_display().value(value).decimals(1).label("bus").unit("dbfs").variant(NumberDisplayVariant::Delta))
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || value.set(12.0)))
        .child(ely_nsh_shadcn::button().label("level").on_press(move || value.set(-0.04)))
}

#[test]
fn the_label_follows_the_value() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:bus -3.5 dbfs").unwrap(), "{:?}", app.screen().texts());
    app.press("raise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:bus +12.0 dbfs").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn a_change_shows_its_sign_and_arrow_unless_it_rounds_to_nothing() {
    let (mut app, _) = start::<Probe>();
    let arrows = |app: &nsh_testing::Headless| app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count();
    assert!(app.shows("−") && arrows(&app) == 1, "{:?}", app.screen().texts());
    app.press("raise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("+") && arrows(&app) == 1, "{:?}", app.screen().texts());
    app.press("level").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:bus 0.0 dbfs").unwrap(), "{:?}", app.screen().texts());
    assert!(!app.shows("+") && !app.shows("−") && arrows(&app) == 0, "{:?}", app.screen().texts());
}

#[component]
fn Edges() -> impl IntoElement {
    view()
        .child(number_display().label("unset"))
        .child(number_display().label("lost").value(f64::NAN).unit("ms"))
        .child(number_display().label("fine").value(0.1 + 0.2).decimals(2))
        .child(number_display().value(7.0))
}

#[test]
fn values_read_as_they_are_formatted() {
    let (app, _) = start::<Edges>();
    for label in ["unset 0", "lost – ms", "fine 0.30", "7"] {
        assert!(app.screen().matches(&format!("label:{label}")).unwrap(), "{label}: {:?}", app.screen().texts());
    }
}
