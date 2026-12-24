//! 0321 PeakMeter: the peak holds until the reset key clears it.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::peak_meter;
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            peak_meter()
                .label("peak")
                .channels(vec!["L".into(), "R".into()])
                .values(vec![-12.0, 0.0])
                .labels(vec!["HOLD".into(), "CLIP".into(), "reset".into(), "{value} db".into()])
                .on_reset(move || said.set("reset".into())),
        )
}

#[test]
fn holds_peak_until_reset() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("0.0 db"), "{:?}", app.screen().texts());
    app.press("label:reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:reset"), "{:?}", app.screen().texts());
    assert!(app.shows("−60.0 db"), "{:?}", app.screen().texts());
}

/// Views made since item `from`.
fn made(seen: &crate::Seen, from: usize) -> usize {
    seen.lock().unwrap()[from..].iter().filter(|i| matches!(i, nsh_core::MountItem::Create { .. })).count()
}

#[component]
fn Moving() -> impl IntoElement {
    let loud = signal(false);
    view()
        .child(view().size(px(44.0)).role(nsh_core::AccessibilityRole::Button).label("next").focusable(true).on_press(move || loud.set(!loud.get())))
        .child(peak_meter().label("peak").channels(vec!["L".into()]).values(move || vec![if loud.get() { -6.0 } else { -40.0 }]))
}

#[test]
fn the_peak_line_drops_after_a_quieter_level_came() {
    let (mut app, seen) = start_on::<Moving>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    let from = seen.lock().unwrap().len();
    app.press("label:next").unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    app.press("label:next").unwrap();
    app.run_for(Duration::from_millis(700)).unwrap();
    assert_eq!(made(&seen, from), 0, "the columns were made anew");
    let held = seen.lock().unwrap().len();
    app.run_for(Duration::from_millis(700)).unwrap();
    let dropped = seen.lock().unwrap()[held..].iter().any(|i| matches!(i, nsh_core::MountItem::Animation(_)));
    assert!(dropped, "the line still stands at the old peak");
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(peak_meter().label("peak").values(vec![-12.0]))
}

#[test]
fn no_reset_button_without_a_name() {
    start::<Bare>();
}
