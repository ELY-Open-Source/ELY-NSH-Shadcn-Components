//! 0009 HoldButton: a hold of `motion::HOLD` confirms, a shorter one does not; Enter confirms at once; a long label stays inside.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{HoldButtonVariant, Size, hold_button, tokens::motion};
use nsh_core::{platform::Os, prelude::*, time::Clock};
use nsh_testing::DragOptions;

use crate::{start, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let confirmed = signal(0);
    view()
        .p(px(40.0))
        .child(hold_button().label("erase").on_confirm(move || confirmed.update(|n| *n += 1)))
        .child(text(move || format!("confirmed:{}", confirmed.get())))
}

fn hold(app: &mut nsh_testing::Headless, ms: f32) {
    app.drag_and_hold("label:erase", point(px(0.0), px(0.0)), DragOptions::default()).unwrap();
    app.run_for(Duration::from_millis(ms as u64)).unwrap();
    app.drop_held().unwrap();
    assert!(app.settle(), "the app never settled");
}

#[test]
fn a_full_hold_confirms_and_a_short_one_does_not() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    hold(&mut app, motion::HOLD / 2.0);
    assert!(app.shows("confirmed:0"), "{:?}", app.screen().texts());
    hold(&mut app, motion::HOLD + 100.0);
    assert!(app.shows("confirmed:1"), "{:?}", app.screen().texts());
}

#[test]
fn enter_confirms_while_focused() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("confirmed:1"), "{:?}", app.screen().texts());
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(160.0)).items_start().child(hold_button().label("Hold to delete every deployment").variant(HoldButtonVariant::Destructive))
}

#[test]
fn a_long_label_stays_inside_the_button() {
    let (mut app, _) = start::<Narrow>();
    assert!(app.settle());
    let nodes = app.screen().layout_nodes();
    let line = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Hold to delete every deployment")).unwrap();
    let button = nodes.iter().find(|n| n.id == app.screen().id("label:Hold to delete every deployment").unwrap()).unwrap();
    let (l, b) = (line.bounds, button.bounds);
    assert!(l.origin.x >= b.origin.x && l.origin.x + l.size.width <= b.origin.x + b.size.width, "label {l:?} spills off the button {b:?}");
    assert!(l.origin.y >= b.origin.y && l.origin.y + l.size.height <= b.origin.y + b.size.height, "label {l:?} spills off the button {b:?}");
}

#[component]
fn Short() -> impl IntoElement {
    view().p(px(40.0)).items_start().child(hold_button().label("Go").size(Size::Small))
}

#[test]
fn a_short_label_still_takes_44pt_touches() {
    let (app, _) = start::<Short>();
    let button = app.screen().layout_nodes().into_iter().find(|n| n.id == app.screen().id("label:Go").unwrap()).unwrap().bounds;
    assert!(button.size.width.0 >= 44.0, "{button:?}");
}
