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

/// The adjustable controls without a name.
fn unnamed(seen: &crate::Seen) -> usize {
    seen.lock().unwrap().iter().filter(|i| matches!(i, nsh_core::MountItem::ViewProps { props, .. } if props.accessibility.role == nsh_core::AccessibilityRole::Adjustable && props.accessibility.label.as_ref().is_none_or(|l| l.is_empty()))).count()
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(dual_knob().labels(vec!["".into(), "fine".into()]))
}

#[test]
fn no_dial_without_a_name() {
    let (_app, seen) = start::<Bare>();
    assert_eq!(unnamed(&seen), 0);
}
