//! 0306 Crossfader: the arrow keys move the fader; a curve key reports its index.

use ely_nsh_shadcn::crossfader;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            crossfader()
                .label("bus")
                .labels(vec!["deck a".into(), "deck b".into(), "center".into()])
                .curves(vec!["smooth".into(), "sharp".into()])
                .on_change(move |v: &f32| said.set(format!("change {v:.2}")))
                .on_curve(move |i: &u32| said.set(format!("curve {i}"))),
        )
}

#[test]
fn keys_move_and_curves_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.05"), "{:?}", app.screen().texts());
    app.press("label:sharp").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:curve 1"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(crossfader().label("bus").curves(vec!["".into(), "sharp".into()]))
}

#[test]
fn the_middle_is_spoken_without_words_for_it() {
    let (_app, seen) = start::<Bare>();
    let spoken = seen.lock().unwrap().iter().rev().find_map(|i| match i {
        nsh_core::MountItem::ViewProps { props, .. } => props.accessibility.value.as_ref().and_then(|v| v.text.as_ref().map(ToString::to_string)),
        _ => None,
    });
    assert_eq!(spoken.as_deref(), Some("0.00"));
}

/// Whether a view is moved by the value a drag drives itself, which runs on past both ends.
fn runs_away(seen: &crate::Seen) -> bool {
    use nsh_core::{MountItem, animation::AnimationProp};
    let items = seen.lock().unwrap();
    let dragged: Vec<_> = items.iter().filter_map(|i| match i {
        MountItem::Gestures { values, .. } => values.pan_x.or(values.pan_y),
        _ => None,
    }).collect();
    assert!(!dragged.is_empty(), "nothing takes a drag");
    items.iter().any(|i| matches!(i, MountItem::AnimationBindings { bindings, .. } if bindings.iter().any(|(prop, node)| matches!(prop, AnimationProp::Transform(_)) && dragged.contains(node))))
}

#[test]
fn the_cap_stays_on_its_rail() {
    let (_app, seen) = start::<Probe>();
    assert!(!runs_away(&seen));
}
