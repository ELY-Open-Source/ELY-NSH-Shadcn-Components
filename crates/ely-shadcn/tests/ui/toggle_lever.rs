//! 0311 ToggleLever: a press throws the lever to the next position.

use ely_nsh_shadcn::toggle_lever;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            toggle_lever()
                .labels(vec!["phantom".into(), "slope".into()])
                .positions(vec![vec!["on".into(), "off".into()], vec!["12".into(), "24".into(), "48".into()]])
                .values(vec![0, 2])
                .on_change(move |ely_nsh_shadcn::ToggleLeverEvent::Change(l, p): &ely_nsh_shadcn::ToggleLeverEvent| said.set(format!("change {l} {p}"))),
        )
}

#[test]
fn a_press_throws_the_lever() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:phantom: on").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 1"), "{:?}", app.screen().texts());
    app.press("label:slope: 48").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1 0"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(toggle_lever().labels(vec!["".into(), "slope".into()]).positions(vec![vec![], vec!["12".into(), "24".into()]]))
}

#[test]
fn no_lever_without_a_name() {
    start::<Bare>();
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

#[component]
fn Rocker() -> impl IntoElement {
    view().child(toggle_lever().labels(vec!["slope".into()]).positions(vec![vec!["12".into(), "24".into()]]).variant(ely_nsh_shadcn::ToggleLeverVariant::Rocker))
}

#[test]
fn the_block_stays_in_its_slot() {
    let (_app, seen) = start::<Rocker>();
    assert!(!runs_away(&seen));
}
