//! 0356 PatchBay: an output then an input patches; a patched input unpatches; clear reports.

use ely_nsh_shadcn::patch_bay;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            patch_bay()
                .label("bay")
                .outputs(vec!["Osc 1".into(), "LFO".into()])
                .inputs(vec!["Pitch".into(), "Cutoff".into()])
                .labels(vec!["Outputs".into(), "Inputs".into(), "Tap an output, then an input to patch.".into(), "Patched {from} to {to}".into(), "Clear all patches".into()])
                .on_patch(move |e: &ely_nsh_shadcn::PatchBayEvent| {
                    if let ely_nsh_shadcn::PatchBayEvent::Patch(o, i) = e {
                        said.set(format!("patch {o} {i}"))
                    }
                })
                .on_unpatch(move |i: &u32| said.set(format!("unpatch {i}")))
                .on_clear(move || said.set("clear".into())),
        )
}

#[test]
fn patch_unpatch_clear() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:LFO").unwrap();
    app.press("label:Cutoff").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:patch 1 1"), "{:?}", app.screen().texts());
    app.press("label:Patched LFO to Cutoff").unwrap();
    assert!(app.shows("said:unpatch 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:Cutoff").unwrap() && !app.screen().matches("label:Patched LFO to Cutoff").unwrap());
    app.press("label:Clear all patches").unwrap();
    assert!(app.shows("said:clear"), "{:?}", app.screen().texts());
}
