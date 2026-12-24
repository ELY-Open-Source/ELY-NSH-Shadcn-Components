//! 0033 SegmentedControl: a press chooses a segment and reports its index; segments too many to fit scroll whole; the chosen label stays readable under the pointer.

use ely_nsh_shadcn::segmented_control;
use nsh_core::{MountItem, animation::{AnimationOp, Driver}, prelude::*};

use crate::{frame, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let index = signal(0_u32);
    view()
        .child(segmented_control().label("zoom").items(vec!["1x".into(), "2x".into(), "4x".into()]).on_change(move |i: &u32| index.set(*i)))
        .child(segmented_control().label("stage").items(["monitor", "playback", "record", "mixdown", "master"].map(SharedString::from).to_vec()))
        .child(text(move || format!("index:{}", index.get())))
}

#[test]
fn a_press_chooses_a_segment() {
    let (mut app, _) = start::<Probe>();
    app.press("label:4x").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("index:2"), "{:?}", app.screen().texts());
}

#[test]
fn the_chosen_label_reads_under_the_pointer() {
    let mut app = start_desktop::<Probe>();
    assert!(app.settle());
    let resting = app.screen().span_style("text:1x").unwrap().color;
    app.hover("label:1x").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().span_style("text:1x").unwrap().color, resting, "the chosen segment's label turns ink on its ink block under the pointer");
}

#[component]
fn Roomy() -> impl IntoElement {
    let wide = signal(false);
    view()
        .child(text("widen").focusable(false).on_press(move |_: &PressEvent| wide.set(true)).focusable(false))
        .child(view().w(move || if wide.get() { px(380.0) } else { px(150.0) }).child(segmented_control().label("stage").items(["a", "playback", "record"].map(SharedString::from).to_vec())))
        .child(segmented_control().label("copy").items(["a1", "playback1", "record1"].map(SharedString::from).to_vec()))
}

#[test]
fn segments_stand_apart_again_once_there_is_room() {
    let mut app = start_desktop::<Roomy>();
    let wide = |app: &nsh_testing::Headless, label: &str| {
        let id = app.screen().press_target(&format!("label:{label}")).unwrap().unwrap();
        app.screen().layout_nodes().iter().find(|n| n.id == id).unwrap().bounds.size.width.0
    };
    assert!(wide(&app, "playback1") - ely_nsh_shadcn::tokens::space::S3.0 * 2.0 >= 50.0, "a control with room is drawn close: {}", wide(&app, "playback1"));
    let close = wide(&app, "playback");
    app.press("text:widen").unwrap();
    assert!(app.settle());
    assert!(wide(&app, "playback") >= close + 15.0, "still close: {close} then {}", wide(&app, "playback"));
}

#[component]
fn Shrinking() -> impl IntoElement {
    let few = signal(false);
    let items = move || ["a", "playback", "record"][..if few.get() { 2 } else { 3 }].iter().map(|n| SharedString::from(*n)).collect::<Vec<_>>();
    view().child(text("shrink").focusable(false).on_press(move |_: &PressEvent| few.set(true)).focusable(false)).child(segmented_control().label("stage").items(items).value(2_u32))
}

#[test]
fn no_thumb_stays_where_the_chosen_segment_was() {
    let mut app = start_desktop::<Shrinking>();
    assert!(app.settle());
    let id = app.screen().press_target("label:record").unwrap().unwrap();
    let nodes = app.screen().layout_nodes();
    let at = nodes.iter().find(|n| n.id == id).unwrap().bounds;
    let same = |b: &Bounds<Points>| (b.size.width - at.size.width).0.abs() < 0.5 && (b.size.height - at.size.height).0.abs() < 0.5;
    let thumbs = nodes.iter().filter(|n| n.id != id && same(&n.bounds)).map(|n| n.id).collect::<Vec<_>>();
    assert!(!thumbs.is_empty(), "there is no thumb");
    app.press("text:shrink").unwrap();
    assert!(app.settle());
    let left = app.screen().layout_nodes().into_iter().filter(|n| thumbs.contains(&n.id) && !n.hidden).count();
    assert_eq!(left, 0, "the thumb stands on no segment");
}

#[component]
fn Pushed() -> impl IntoElement {
    let step = signal(0);
    let items = move || [" ", "alpha", "be"][if step.get() == 0 { 1 } else { 0 }..].iter().map(|n| SharedString::from(*n)).collect::<Vec<_>>();
    view()
        .child(text("push").focusable(false).on_press(move |_: &PressEvent| step.update(|n| *n += 1)).focusable(false))
        .child(segmented_control().label("stage").items(items).value(Prop::bind(move || if step.get() == 1 { 1_u32 } else { 2 })))
}

#[test]
fn the_thumb_follows_its_segment_when_an_unnamed_one_comes_first() {
    let mut app = start_desktop::<Pushed>();
    for chosen in ["alpha", "be"] {
        app.press("text:push").unwrap();
        assert!(app.settle());
        let id = app.screen().press_target(&format!("label:{chosen}")).unwrap().unwrap();
        let nodes = app.screen().layout_nodes();
        let at = nodes.iter().find(|n| n.id == id).unwrap().bounds.size;
        let thumbs = nodes.iter().filter(|n| n.id != id && !n.hidden && (n.bounds.size.width - at.width).0.abs() < 0.5 && (n.bounds.size.height - at.height).0.abs() < 0.5).count();
        assert_eq!(thumbs, 1, "no thumb is as wide as {chosen}");
    }
}

#[component]
fn Returning() -> impl IntoElement {
    let step = signal(0);
    let items = move || [&["a", "b", "record"][..], &["a", "b"], &["a", "playback", "record"]][step.get().min(2)].iter().map(|n| SharedString::from(*n)).collect::<Vec<_>>();
    view().child(ely_nsh_shadcn::button().label("step").on_press(move || step.update(|n| *n += 1))).child(segmented_control().label("stage").items(items).value(2_u32))
}

#[test]
fn nothing_is_kept_of_a_segment_that_went() {
    let (mut app, seen) = start::<Returning>();
    let at = |app: &nsh_testing::Headless| frame(&seen, app.screen().press_target("label:record").unwrap().unwrap()).origin.x.0;
    let before = at(&app);
    app.press("label:step").unwrap();
    assert!(app.settle());
    let mark = seen.lock().unwrap().len();
    app.press("label:step").unwrap();
    assert!(app.settle());
    assert!((at(&app) - before).abs() > 1.0, "the segment came back where it was");
    let kept = seen.lock().unwrap()[mark..].iter().filter(|item| match item {
        MountItem::Animation(AnimationOp::Set { value: x, .. } | AnimationOp::Start { driver: Driver::Spring { to: x, .. }, .. }) => (x - before).abs() < 0.01,
        _ => false,
    }).count();
    assert_eq!(kept, 0, "the thumb went to the place the segment had before it was taken out");
}
