//! 0106 ScrollArea: it keeps its height and names its region for screen readers; it draws a thumb of its own unless it is native.

use ely_nsh_shadcn::{ScrollAreaVariant, scroll_area, tokens::size::TOUCH_MIN};
use nsh_core::prelude::*;
use nsh_testing::{DragOptions, Headless};

use crate::{reach, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let tall = signal(0.0_f32);
    view()
        .child(scroll_area().label("event log").children((0..40).map(|i| text(format!("line {i}"))).collect::<Vec<_>>()).on_layout(move |b: &Bounds<Points>| tall.set(b.size.height.0)))
        .child(text(move || format!("tall:{}", tall.get())))
}

#[test]
fn keeps_its_height() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("tall:320"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:region[event log]").unwrap());
}

/// Whether a thumb lies in the last 8 pt of the region, shorter than it.
fn has_thumb(app: &Headless) -> bool {
    app.screen().layout_nodes().iter().any(|n| n.bounds.origin.x >= px(390.0 - 8.0) && n.bounds.size.height > px(0.0) && n.bounds.size.height < px(300.0))
}

#[component]
fn Native() -> impl IntoElement {
    view().child(scroll_area().label("log").variant(ScrollAreaVariant::Native).children((0..40).map(|i| text(format!("line {i}"))).collect::<Vec<_>>()))
}

#[test]
fn only_its_own_look_draws_a_thumb() {
    let mut app = start_desktop::<Probe>();
    app.scroll("label:event log", px(100.0)).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(has_thumb(&app), "{:?}", app.screen().layout_nodes().iter().map(|n| n.bounds).collect::<Vec<_>>());
    let mut app = start_desktop::<Native>();
    app.scroll("label:log", px(100.0)).unwrap();
    assert!(app.settle());
    assert!(!has_thumb(&app));
}

#[test]
fn a_finger_on_the_thumb_scrolls_the_content() {
    let (mut app, seen) = start::<Probe>();
    app.scroll("label:event log", px(100.0)).unwrap();
    let nodes = app.screen().layout_nodes();
    let thumb = nodes.iter().rfind(|n| n.bounds.origin.x + n.bounds.size.width >= px(390.0 - 8.0) && n.bounds.size.height > px(0.0) && n.bounds.size.height < px(300.0) && n.text.is_none()).unwrap().id;
    let target = reach(&seen.lock().unwrap(), thumb);
    assert!(target.width >= TOUCH_MIN && target.height >= TOUCH_MIN, "a finger needs 44 pt: {target:?}");
    let top = |app: &Headless| app.screen().layout("text:line 0").unwrap().unwrap().bounds.origin.y;
    let before = top(&app);
    app.drag(&format!("view:{thumb}"), Point::new(px(0.0), px(60.0)), DragOptions::default()).unwrap();
    assert!(top(&app) < before, "the thumb is too thin to hold: {before:?}, then {:?}", top(&app));
}
