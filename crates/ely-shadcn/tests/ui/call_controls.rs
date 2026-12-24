//! 0280 CallControls: the toggles flip their words and report; the end key reports.

use ely_nsh_shadcn::call_controls;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            call_controls()
                .label("call")
                .labels(vec!["mute".into(), "unmute".into(), "camera off".into(), "camera on".into(), "share".into(), "stop sharing".into(), "end".into(), "more".into(), "live".into()])
                .on_mute(move |on: &bool| said.set(format!("mute {on}")))
                .on_end(move || said.set("end".into())),
        )
}

#[test]
fn toggles_flip_and_end_reports() {
    let (mut app, _) = start::<Probe>();
    app.press("label:mute").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:mute true"), "{:?}", app.screen().texts());
    app.press("label:unmute").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:mute false"), "{:?}", app.screen().texts());
    app.press("label:end").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:end"), "{:?}", app.screen().texts());
}

#[component]
fn Pill() -> impl IntoElement {
    view().w(px(280.0)).child(
        call_controls()
            .label("call")
            .labels(vec!["mute".into(), "unmute".into(), "camera off".into(), "camera on".into(), "share".into(), "stop sharing".into(), "end".into(), "more".into(), "live".into()])
            .variant(ely_nsh_shadcn::CallControlsVariant::Floating),
    )
}

#[test]
fn a_pill_with_every_button_keeps_inside_a_narrow_phone() {
    let (app, _) = start::<Pill>();
    let end = app.screen().layout("label:end").unwrap().unwrap().bounds;
    assert!(end.origin.x + end.size.width <= px(280.0), "{end:?}");
}
