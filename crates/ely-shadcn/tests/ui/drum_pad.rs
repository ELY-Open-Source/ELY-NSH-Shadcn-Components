//! 0313 DrumPad: a press hits the pad; a number key hits its pad.

use ely_nsh_shadcn::drum_pad;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            drum_pad()
                .pads(vec!["kick".into(), "snare".into()])
                .labels(vec!["vel {value}".into(), String::new().into()])
                .on_hit(move |ely_nsh_shadcn::DrumPadEvent::Hit(p, _): &ely_nsh_shadcn::DrumPadEvent| said.set(format!("hit {p}"))),
        )
}

#[test]
fn a_press_hits_the_pad() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:snare").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:hit 1"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("1").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:hit 0"), "{:?}", app.screen().texts());
    assert!(app.shows("kick · vel 100"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(drum_pad().pads(vec!["kick".into(), "".into()]))
}

#[test]
fn no_pad_without_a_name() {
    start::<Bare>();
}
