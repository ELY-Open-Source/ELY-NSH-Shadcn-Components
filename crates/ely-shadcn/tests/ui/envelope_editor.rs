//! 0346 EnvelopeEditor: with the attack point focused the arrows lengthen the attack and the readout follows.

use ely_nsh_shadcn::envelope_editor;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            envelope_editor()
                .label("adsr")
                .values(vec![0.1, 0.3, 0.6, 0.5])
                .labels(vec!["Attack".into(), "Decay".into(), "Sustain".into(), "Release".into(), "{stage}: {value}".into(), "{stage} breakpoint".into()])
                .on_change(move |ely_nsh_shadcn::EnvelopeEditorEvent::Change(stage, v): &ely_nsh_shadcn::EnvelopeEditorEvent| said.set(format!("change {stage} {v:.2}"))),
        )
}

#[test]
fn arrows_move_the_attack() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:Attack breakpoint").unwrap());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 0.12") && app.shows("Attack: 0.12"), "{:?}", app.screen().texts());
}
