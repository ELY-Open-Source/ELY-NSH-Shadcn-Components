//! 0304 DualKnob: the arrow keys turn the focused ring.

use ely_nsh_shadcn::dual_knob;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            dual_knob()
                .labels(vec!["coarse".into(), "fine".into(), "outer {outer} // inner {inner}".into()])
                .outer(0.5)
                .inner(0.5)
                .on_change(move |ely_nsh_shadcn::DualKnobEvent::Change(r, v): &ely_nsh_shadcn::DualKnobEvent| said.set(format!("change {r} {v:.2}"))),
        )
}

#[test]
fn up_turns_the_outer_ring() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 0.51"), "{:?}", app.screen().texts());
}
