//! 0335 ArpeggiatorPanel: the choice of modes and the latch button report.

use ely_nsh_shadcn::arpeggiator_panel;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            arpeggiator_panel()
                .label("arp")
                .modes(vec!["Up".into(), "Down".into()])
                .rates(vec!["1/8".into(), "1/16".into()])
                .labels(vec!["Octaves".into(), "Gate".into(), "Latch".into(), "Mode".into(), "Rate".into()])
                .on_mode(move |i: &u32| said.set(format!("mode {i}")))
                .on_latch(move |on: &bool| said.set(format!("latch {on}"))),
        )
}

#[test]
fn mode_and_latch_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("text:Down").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
    app.press("label:Latch").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:latch true"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    ely_nsh_shadcn::arpeggiator_panel().label("arp")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Hostile() -> impl IntoElement {
    ely_nsh_shadcn::arpeggiator_panel().label("arp").labels(vec!["Octaves".into(), "Gate".into(), "Latch".into()]).values(vec![f32::NAN, 1e9, f32::NAN, f32::NAN])
}

#[test]
fn values_that_are_no_numbers_show_the_least() {
    let (app, _) = crate::start::<Hostile>();
    assert!(app.shows("5%") && app.shows("1"), "{:?}", app.screen().texts());
}
