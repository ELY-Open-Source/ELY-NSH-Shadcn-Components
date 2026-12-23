//! 0355 PatchCable: a tap on a jack moves the plug there and the plug's name follows.

use ely_nsh_shadcn::patch_cable;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            patch_cable()
                .label("cable")
                .jacks(vec!["OUT A".into(), "OUT B".into(), "CV IN".into(), "FM IN".into()])
                .values(vec![0, 2])
                .labels(vec!["Patch from {from} to {to}".into()])
                .on_change(move |ely_nsh_shadcn::PatchCableEvent::Change(f, t): &ely_nsh_shadcn::PatchCableEvent| said.set(format!("change {f} {t}"))),
        )
}

#[test]
fn jack_moves_the_plug() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:Patch from OUT A to CV IN").unwrap());
    app.press("label:FM IN").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 3"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:Patch from OUT A to FM IN").unwrap());
}
