//! 0089 AvatarGroup: past the most it counts the rest; screen readers hear the shown names and the count; where the space is narrow fewer show; a press reports.

use std::collections::HashMap;

use ely_nsh_shadcn::{Size, avatar_group};
use nsh_core::{
    MountItem, NodeId, ViewKind,
    animation::{AnimationOp, AnimationProp, Driver, MathOp, Operand, Output},
    prelude::*,
};
use nsh_testing::Headless;

use crate::{Seen, start};

fn names() -> Vec<SharedString> {
    vec!["ada lin".into(), "bo chen".into(), "cy dee".into(), "di eve".into()]
}

#[component]
fn Probe() -> impl IntoElement {
    let presses = signal(0);
    view()
        .child(avatar_group().names(names()).max(2).label("ops").overflow("+{n}").more("{n} more").on_press(move || presses.update(|n| *n += 1)))
        .child(text(move || format!("presses:{}", presses.get())))
}

#[test]
fn counts_the_rest() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("+2") && app.shows("AL") && !app.shows("CD"), "{:?}", app.screen().texts());
    app.press("label:ops: ada lin, bo chen, 2 more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("presses:1"), "{:?}", app.screen().texts());
}

#[component]
fn Narrow() -> impl IntoElement {
    view()
        .child(view().w(px(100.0)).child(avatar_group().names(names()).label("tight").overflow("+{n}").more("{n} more")))
        .child(avatar_group().names(names()).label("all").overflow("+{n}").more("{n} more"))
        .child(avatar_group().names(Vec::new()).label("nobody"))
        .child(avatar_group().names(vec!["ada lin".into()]))
}

#[test]
fn what_does_not_fit_is_counted() {
    let (app, _) = start::<Narrow>();
    assert!(app.screen().matches("label:tight: ada lin, bo chen, 2 more").unwrap(), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:all: ada lin, bo chen, cy dee, di eve").unwrap(), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:ada lin").unwrap(), "a group without a label is its people: {:?}", app.screen().texts());
    assert!(!app.screen().matches("label:nobody").unwrap(), "a group without people takes no room");
    let group = app.screen().layout("label:tight: ada lin, bo chen, 2 more").unwrap().unwrap().bounds;
    assert!(group.size.width <= px(100.0), "{group:?}");
}

#[component]
fn Leaving() -> impl IntoElement {
    let people = signal(names());
    let leave = move || people.set(vec!["ada lin".into()]);
    let group = move || view().w(px(100.0)).child(avatar_group().names(people).label("tight").overflow("+{n}").more("{n} more").on_press(leave));
    view().child(catch_error(group, |error, _| text(format!("failed: {}", error.message))))
}

#[test]
fn a_tight_group_follows_a_shorter_list() {
    let (mut app, _) = start::<Leaving>();
    app.press("label:tight: ada lin, bo chen, 2 more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().texts(), ["AL"]);
    assert!(app.screen().matches("label:tight: ada lin").unwrap());
}

#[component]
fn Exact() -> impl IntoElement {
    let people = signal(names());
    let leave = move || people.update(|p| drop(p.pop()));
    view().child(view().w(px(88.0)).child(avatar_group().names(people).label("exact").overflow("+{n}").more("{n} more").on_press(leave)))
}

#[test]
fn a_shorter_list_that_fits_shows_whole() {
    let (mut app, _) = start::<Exact>();
    assert_eq!(app.screen().texts(), ["AL", "BC", "+2"]);
    app.press("role:button").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().texts(), ["AL", "BC", "CD"], "three avatars are 88 pt wide");
}

/// Where the value of animation node `node` comes to rest, as the operations sent say.
fn rest(ops: &[AnimationOp], node: NodeId) -> f32 {
    let of = |operand: &Operand| match operand {
        Operand::Node(node) => rest(ops, *node),
        Operand::Const(value) => *value,
    };
    ops.iter().rev().find_map(|op| match op {
        AnimationOp::CreateValue { node: n, value } | AnimationOp::Set { node: n, value } if *n == node => Some(*value),
        AnimationOp::Start { node: n, driver: Driver::Spring { to, .. } | Driver::Timing { to, .. }, .. } if *n == node => Some(*to),
        AnimationOp::CreateInterpolate { node: n, input, input_range, output: Output::Numbers(out), .. } if *n == node => {
            let share = (rest(ops, *input) - input_range[0]) / (input_range[1] - input_range[0]);
            Some(out[0] + share * (out[1] - out[0]))
        }
        AnimationOp::CreateMath { node: n, op: MathOp::Mul, a, b } if *n == node => Some(of(a) * of(b)),
        _ => None,
    }).unwrap_or_default()
}

/// The left and right edges the texts on screen come to rest at, their views' bound moves along x applied.
fn drawn(app: &Headless, seen: &Seen) -> HashMap<String, (f32, f32)> {
    let items = seen.lock().unwrap();
    let ops: Vec<AnimationOp> = items.iter().filter_map(|i| if let MountItem::Animation(op) = i { Some(op.clone()) } else { None }).collect();
    let nodes = app.screen().layout_nodes();
    let moved = |id: NodeId| items.iter().rev().find_map(|i| match i {
        MountItem::AnimationBindings { id: of, bindings } if *of == id => bindings.iter().find_map(|(prop, node)| matches!(prop, AnimationProp::Transform(_)).then(|| rest(&ops, *node))),
        _ => None,
    }).unwrap_or_default();
    nodes.iter().filter_map(|n| {
        let (mut by, mut up) = (moved(n.id), nodes.iter().find(|p| p.id == n.parent));
        while let Some(view) = up {
            by += moved(view.id);
            up = nodes.iter().find(|p| p.id == view.parent);
        }
        let (left, width) = (n.bounds.origin.x.0 + by, n.bounds.size.width.0);
        Some((n.text.as_ref()?.text.text.clone(), (left, left + width)))
    }).collect()
}

#[component]
fn Crowd() -> impl IntoElement {
    let group = |label: &'static str, names: &str| avatar_group().names(names.chars().map(|c| SharedString::from(format!("{c} {c}"))).collect::<Vec<_>>()).label(label).max(7).size(Size::Large);
    view().child(group("left", "abcdefg")).child(view().flex_row().justify_end().child(group("right", "hijklmn")))
}

#[test]
fn a_group_that_spreads_stays_on_screen() {
    let (mut app, seen) = start::<Crowd>();
    app.set_viewport(nsh_core::Size::new(px(320.0), px(568.0))).unwrap();
    for (side, first, last) in [("left", "AA", "GG"), ("right", "HH", "NN")] {
        app.press(&format!("label:/^{side}/")).unwrap();
        assert!(app.settle(), "the app never settled");
        let drawn = drawn(&app, &seen);
        let (first, last) = (drawn[first], drawn[last]);
        assert!(first.0 >= 0.0 && last.1 <= 320.0, "{side}: {first:?} to {last:?}");
        assert!(last.0 - first.0 > 6.0 * 42.0, "{side}: it spreads into the room there is, {first:?} to {last:?}");
    }
}

#[component]
fn Uncounted() -> impl IntoElement {
    view().child(avatar_group().names(names()).max(2).label("ops"))
}

#[test]
fn a_count_without_its_text_shows_a_figure() {
    let (app, _) = start::<Uncounted>();
    assert_eq!(app.screen().texts(), ["AL", "BC"]);
    assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count(), 1);
    assert!(app.screen().matches("label:ops: ada lin, bo chen, cy dee, di eve").unwrap(), "the ones not shown are heard by name");
}

#[component]
fn Untold() -> impl IntoElement {
    view()
        .child(avatar_group().names(vec!["ada lin".into()]).max(0))
        .child(avatar_group().names(names()).max(2).more(" "))
        .child(avatar_group().names(vec![" ".into(), " ".into()]).label(" "))
}

#[test]
fn without_a_text_for_the_rest_every_name_is_heard() {
    let (app, _) = start::<Untold>();
    for heard in ["ada lin", "ada lin, bo chen, cy dee, di eve", "2"] {
        assert_eq!(app.screen().count(&format!("role:button[{heard}]")), Ok(1), "{heard}");
    }
}
