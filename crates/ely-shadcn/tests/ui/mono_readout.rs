//! 0072 MonoReadout: screen readers hear the reading alone; the window keeps its width while the digits change, and widens or shrinks them when they do not fit; a long unit gives way to them.

use ely_nsh_shadcn::{MonoReadoutVariant, mono_readout};
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::{number_display::drawn, start};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(SharedString::from("440.00"));
    view()
        .items_start()
        .child(mono_readout().label("carrier").value(value).unit("hz").places(7))
        .child(ely_nsh_shadcn::button().label("drop").on_press(move || value.set("9.50".into())))
        .child(ely_nsh_shadcn::button().label("overflow").on_press(move || value.set("123456789.00".into())))
}

/// The width of the readout named `label`.
fn width(app: &Headless, label: &str) -> f32 {
    app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds.size.width.0
}

#[test]
fn screen_readers_hear_the_reading_and_not_the_room_around_it() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:carrier 440.00 hz").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn the_window_keeps_its_width_while_the_reading_changes() {
    let (mut app, _) = start::<Probe>();
    let before = width(&app, "carrier 440.00 hz");
    app.press("drop").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(width(&app, "carrier 9.50 hz"), before);
    app.press("overflow").unwrap();
    assert!(app.settle());
    assert!(width(&app, "carrier 123456789.00 hz") > before, "a longer reading is cut");
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(120.0)).child(mono_readout().label("rail").value("1234567.89").places(9).variant(MonoReadoutVariant::Outline))
}

#[test]
fn a_window_too_narrow_for_the_reading_stays_in_its_column() {
    let (app, _) = start::<Narrow>();
    assert!(width(&app, "rail 1234567.89") <= 120.5);
}

#[component]
fn LongUnit() -> impl IntoElement {
    let unit = signal(SharedString::from("s"));
    view()
        .w(px(200.0))
        .items_start()
        .child(mono_readout().label("build").value("1234.5").unit(unit).places(5))
        .child(ely_nsh_shadcn::button().label("spell out").on_press(move || unit.set("seconds per deployment".into())))
}

#[test]
fn a_unit_wider_than_the_window_leaves_the_digits_alone() {
    let (mut app, seen) = start::<LongUnit>();
    let before = drawn(&app, &seen);
    assert_eq!(before.len(), 5, "{before:?}");
    app.press("spell out").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(drawn(&app, &seen), before);
    let unit = app.screen().layout("text:seconds per deployment").unwrap().unwrap().bounds;
    assert!((unit.origin.x + unit.size.width).0 <= 200.0, "{unit:?}");
}

#[component]
fn Roomy() -> impl IntoElement {
    view()
        .items_start()
        .child(mono_readout().label("most").value("1").places(20))
        .child(mono_readout().label("endless").value("1").places(4000))
}

#[test]
fn it_keeps_room_for_twenty_digits_at_most() {
    let (app, _) = start::<Roomy>();
    assert_eq!(width(&app, "endless 1"), width(&app, "most 1"));
}
