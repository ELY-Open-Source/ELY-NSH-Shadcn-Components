//! 0072 MonoReadout: screen readers hear the reading alone; the window keeps its width while the digits change, and widens or shrinks them when they do not fit.

use ely_nsh_shadcn::{MonoReadoutVariant, mono_readout};
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::start;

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
