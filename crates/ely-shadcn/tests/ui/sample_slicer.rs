//! 0351 SampleSlicer: the count follows the markers; a slice auditions and the mode keys report.

use ely_nsh_shadcn::{sample_slicer, tokens::size};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let peaks: Vec<f32> = (0..64).map(|i| if i % 16 == 0 { 1.0 } else { 0.3 }).collect();
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            sample_slicer()
                .label("slicer")
                .peaks(peaks)
                .values(vec![0.25, 0.5, 0.75])
                .modes(vec!["Grid".into(), "Transient".into()])
                .labels(vec!["Audition slice {n}".into(), "Move slice {n} marker".into(), "Slices: {n}".into()])
                .on_play(move |i: &u32| said.set(format!("play {i}")))
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn slices_audition_and_mode() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Slices: 4"), "{:?}", app.screen().texts());
    app.press("label:Audition slice 2").unwrap();
    assert!(app.shows("said:play 1"), "{:?}", app.screen().texts());
    app.press("text:Transient").unwrap();
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
}

#[component]
fn Eighths() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .w(px(320.0))
        .child(text(move || format!("said:{}", said.get())))
        .child(
            sample_slicer()
                .label("slicer")
                .values((1..8).map(|i| i as f32 / 8.0).chain([0.001, 0.501, 0.999, f32::NAN]).collect::<Vec<_>>())
                .labels(vec!["slice {n}".into(), "cut {n}".into(), "{n} slices".into()])
                .on_play(move |i: &u32| said.set(format!("play {i}")))
                .on_move(move |e: &ely_nsh_shadcn::SampleSlicerEvent| {
                    if let ely_nsh_shadcn::SampleSlicerEvent::Move(k, to) = e {
                        said.set(format!("move {k} {}", *to > 0.125))
                    }
                }),
        )
}

#[test]
fn a_finger_hits_every_slice_and_its_marker() {
    let (mut app, _) = start::<Eighths>();
    assert!(app.shows("8 slices"), "cuts on another or on an end are left out: {:?}", app.screen().texts());
    for n in 1..=8 {
        let slice = app.screen().layout(&format!("label:slice {n}")).unwrap().unwrap().bounds.size;
        assert!(slice.width >= size::TOUCH_MIN, "slice {n} is {:?} wide", slice.width);
    }
    app.press("label:slice 3").unwrap();
    assert!(app.shows("said:play 2"), "{:?}", app.screen().texts());
    app.drag("label:cut 1", point(px(30.0), px(0.0)), Default::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:move 0 true"), "{:?}", app.screen().texts());
}

/// Markers that crowd a grid line, an onset and both ends.
const CROWDED: [f32; 7] = [1.0 / 64.0, 0.05, 0.24, 0.26, 0.5, 0.52, 63.0 / 64.0];

#[component]
fn Crowded() -> impl IntoElement {
    let (cuts, moved) = (signal(CROWDED.to_vec()), signal(0));
    let peaks: Vec<f32> = (0..64).map(|i| if [1, 16, 17, 40].contains(&i) { 1.0 } else { 0.0 }).collect();
    view()
        .child(text(move || format!("cuts:{}", cuts.get().iter().map(|c| c.to_string()).collect::<Vec<_>>().join(","))))
        .child(text(move || format!("moved:{}", moved.get() > 0)))
        .child(
            sample_slicer()
                .label("slicer")
                .peaks(peaks)
                .values(move || cuts.get())
                .modes(vec!["Grid".into(), "Transient".into()])
                .labels(vec!["slice {n}".into(), "cut {n}".into(), "{n} slices".into()])
                .on_move(move |e: &ely_nsh_shadcn::SampleSlicerEvent| {
                    if let ely_nsh_shadcn::SampleSlicerEvent::Move(k, to) = e {
                        cuts.update(|c| c[*k as usize] = *to);
                        moved.update(|m| *m += 1);
                    }
                }),
        )
}

#[test]
fn a_snap_keeps_every_marker_in_order_and_reports_what_moved() {
    let (mut app, _) = start::<Crowded>();
    for mode in ["Transient", "Grid", "Transient"] {
        app.press(&format!("text:{mode}")).unwrap();
        assert!(app.settle());
        let texts = app.screen().texts().into_iter().map(|t| t.to_string()).collect::<Vec<_>>();
        let cuts: Vec<f32> = texts.iter().find_map(|t| t.strip_prefix("cuts:")).unwrap().split(',').map(|c| c.parse().unwrap()).collect();
        assert!(app.shows("8 slices") && app.shows("moved:true"), "{mode}: {texts:?}");
        assert_eq!(cuts.len(), CROWDED.len(), "{mode}: {cuts:?}");
        let ends = [0.0].into_iter().chain(cuts.iter().copied()).chain([1.0]).collect::<Vec<_>>();
        assert!(ends.windows(2).all(|e| e[1] - e[0] >= 1.0 / 64.0 - f32::EPSILON), "{mode}: {cuts:?}");
    }
}

#[test]
fn the_scroller_cuts_no_touch_on_a_marker() {
    let (app, seen) = start::<Eighths>();
    let nodes = app.screen().layout_nodes();
    let scroller = nodes.iter().find(|n| n.scroll.is_some()).expect("the lane scrolls").bounds;
    let items = seen.lock().unwrap();
    for n in 1..=7 {
        let id = app.screen().id(&format!("label:cut {n}")).unwrap();
        let (at, slop) = (nodes.iter().find(|n| n.id == id).unwrap().bounds, crate::slop_of(&items, id));
        let top = (at.origin.y - slop.top).max(scroller.origin.y);
        let bottom = (at.origin.y + at.size.height + slop.bottom).min(scroller.origin.y + scroller.size.height);
        assert!(bottom - top >= size::TOUCH_MIN - px(0.01), "marker {n} takes {:?}", bottom - top);
    }
}

#[test]
fn a_marker_shares_no_touch_with_the_modes() {
    let (app, seen) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let bounds = |target: &str| nodes.iter().find(|n| n.id == app.screen().press_target(target).unwrap().unwrap()).unwrap().bounds;
    let id = app.screen().id("label:Move slice 1 marker").unwrap();
    let marker = nodes.iter().find(|n| n.id == id).unwrap().bounds;
    let (mode, slop) = (bounds("text:Grid"), crate::slop(&app, &seen, "text:Grid"));
    let (below, items) = (mode.origin.y + mode.size.height + slop.bottom, seen.lock().unwrap());
    assert!(below <= marker.origin.y - crate::slop_of(&items, id).top, "the modes reach to {below:?}, over {marker:?}");
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(sample_slicer().label("bare").values(vec![0.5]).variant(ely_nsh_shadcn::SampleSlicerVariant::Plain)).child(text("under"))
}

#[test]
fn without_modes_and_a_count_no_line_is_kept_for_them() {
    let (app, _) = start::<Wordless>();
    let top = app.screen().layout("label:bare").unwrap().unwrap().bounds.origin.y.0;
    assert!(top <= size::TOUCH_MIN.0, "the lane starts at {top}");
}

#[test]
fn a_marker_keeps_its_touches_inside_the_slicer() {
    let (app, seen) = start::<Wordless>();
    let (nodes, items) = (app.screen().layout_nodes(), seen.lock().unwrap());
    let markers: Vec<_> = nodes.iter().filter(|n| crate::listens(&items, n.id, nsh_core::EventKind::PanEnd)).collect();
    assert!(!markers.is_empty(), "a marker is dragged");
    for m in markers {
        let top = m.bounds.origin.y - crate::slop_of(&items, m.id).top;
        assert!(top.0 > -0.01, "a marker's touches start at {top:?}, above the slicer");
    }
}
