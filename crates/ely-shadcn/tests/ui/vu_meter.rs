//! 0320 VuMeter: the loudest channel is read out and spoken.

use ely_nsh_shadcn::vu_meter;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(vu_meter().label("vu").channels(vec!["L".into(), "R".into()]).values(vec![-3.0, 1.0]).readout("{value} vu"))
}

#[test]
fn loudest_channel_is_read() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("+1.0 vu"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:vu +1.0 vu").unwrap());
}

/// Views made since item `from`.
fn made(seen: &crate::Seen, from: usize) -> usize {
    seen.lock().unwrap()[from..].iter().filter(|i| matches!(i, nsh_core::MountItem::Create { .. })).count()
}

#[component]
fn Moving() -> impl IntoElement {
    let loud = signal(false);
    view()
        .child(view().size(px(44.0)).role(nsh_core::AccessibilityRole::Button).label("louder").focusable(true).on_press(move || loud.set(true)))
        .child(vu_meter().label("vu").channels(vec!["L".into(), "R".into()]).values(move || if loud.get() { vec![-3.0, -4.0] } else { vec![-9.0, -8.0] }).readout("{value} vu"))
}

#[test]
fn a_new_level_moves_the_needles_it_has() {
    let (mut app, seen) = start::<Moving>();
    let from = seen.lock().unwrap().len();
    app.press("label:louder").unwrap();
    assert!(app.settle());
    assert!(app.shows("−3.0 vu"), "{:?}", app.screen().texts());
    assert_eq!(made(&seen, from), 0, "the dials were made anew");
}

#[component]
fn Broken() -> impl IntoElement {
    view().child(vu_meter().label("vu").values(vec![f32::NAN, f32::INFINITY]).readout("{value} vu"))
}

#[test]
fn a_level_that_is_no_number_reads_as_a_dash() {
    let (app, _) = start::<Broken>();
    assert!(app.shows("– vu"), "{:?}", app.screen().texts());
}
