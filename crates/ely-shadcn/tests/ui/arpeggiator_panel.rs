//! 0335 ArpeggiatorPanel: the mode selector and latch key report.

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
                .modes(vec!["UP".into(), "DOWN".into()])
                .rates(vec!["1/8".into(), "1/16".into()])
                .labels(vec!["OCT".into(), "GATE".into(), "LATCH".into()])
                .on_mode(move |i: &u32| said.set(format!("mode {i}")))
                .on_latch(move |on: &bool| said.set(format!("latch {on}"))),
        )
}

#[test]
fn mode_and_latch_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("text:DOWN").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
    app.press("label:LATCH").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:latch true"), "{:?}", app.screen().texts());
}
