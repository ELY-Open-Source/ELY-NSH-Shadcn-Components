//! 0309 TouchStrip: the arrow keys nudge the strip; pitch mode recenters it.

use ely_nsh_shadcn::touch_strip;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            touch_strip()
                .label("ribbon")
                .modes(vec!["pitch".into(), "mod".into()])
                .labels(vec!["hold".into(), "{value}%".into()])
                .mode(1)
                .on_change(move |v: &f32| said.set(format!("change {v:.2}")))
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn keys_nudge_and_pitch_recenters() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..3 {
        app.press_key("tab").unwrap();
    }
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.02"), "{:?}", app.screen().texts());
    app.press("label:pitch").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.50"), "{:?}", app.screen().texts());
    assert!(app.shows("0%"), "{:?}", app.screen().texts());
}

#[component]
fn Dragged() -> impl IntoElement {
    let count = signal(0);
    view().child(text(move || format!("changes:{}", count.get()))).child(touch_strip().label("ribbon").mode(1).on_change(move |_: &f32| count.set(count.get() + 1)))
}

#[test]
fn a_drag_reports_once() {
    let (mut app, seen) = start::<Dragged>();
    let empty = seen.lock().unwrap().iter().any(|i| matches!(i, nsh_core::MountItem::ViewProps { props, .. } if props.accessibility.value.as_ref().is_some_and(|v| v.text.as_ref().is_some_and(|t| t.is_empty()))));
    assert!(!empty, "the value is spoken as nothing");
    app.drag("label:ribbon", point(px(60.0), px(0.0)), nsh_testing::DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("changes:1"), "{:?}", app.screen().texts());
}
