//! Hardware with short, long or many names on a narrow phone: nothing covers another part, and each control is a finger wide.

use ely_nsh_shadcn::*;
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::{Headless, LayoutNode};

use crate::{LONG_LABEL, shared_touches, start_wide};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// Short words that do not fit a pad or an end of a scale together.
const WORDS: &str = "one two six ten one two six ten";

/// The boxes of the texts that read `words`.
fn boxes(app: &Headless, words: &str) -> Vec<Bounds<Points>> {
    app.screen().layout_nodes().into_iter().filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text == words)).map(|n| n.bounds).collect()
}

/// Whether `a` and `b` cover each other.
fn cross(a: &Bounds<Points>, b: &Bounds<Points>) -> bool {
    let common = a.intersect(b).size;
    common.width > px(0.01) && common.height > px(0.01)
}

#[component]
fn Reset() -> impl IntoElement {
    peak_meter().label("peak").values(vec![-12.0]).labels(vec![" ".into(), " ".into(), "reset".into()])
}

#[test]
fn a_reset_button_without_words_is_a_finger_wide() {
    start_wide::<Reset>(PHONE);
}

#[component]
fn Many() -> impl IntoElement {
    peak_meter().label("peak").channels(vec![LONG_LABEL.into(); 5]).values(vec![-12.0; 5])
}

#[test]
fn many_columns_keep_to_a_phone() {
    start_wide::<Many>(PHONE);
}

#[component]
fn Functions() -> impl IntoElement {
    shift_key().labels(vec!["shift".into()]).secondary(vec![LONG_LABEL.into(), LONG_LABEL.into()])
}

#[test]
fn a_finger_takes_one_function_while_shift_is_latched() {
    let (mut app, seen) = start_wide::<Functions>(PHONE);
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for key in ["tab", "enter"] {
        app.press_key(key).unwrap();
    }
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().enabled(&format!("label:{LONG_LABEL} >> nth=0")).unwrap(), "shift is not latched");
    assert_eq!(shared_touches(&seen.lock().unwrap()), Vec::<String>::new());
}

#[component]
fn Dots() -> impl IntoElement {
    led_bar().label("bar").value(0.5).segments(32_u32).readout(LONG_LABEL).variant(LedBarVariant::Dot)
}

#[test]
fn lights_show_beside_a_long_readout() {
    let (app, _) = start_wide::<Dots>(PHONE);
    let nodes: Vec<LayoutNode> = app.screen().layout_nodes();
    let cells: Vec<_> = nodes.iter().filter(|n| nodes.iter().filter(|c| c.parent == n.parent).count() == 32).map(|n| n.id).collect();
    let lamps: Vec<_> = nodes.iter().filter(|n| cells.contains(&n.parent)).map(|n| n.bounds.size.width).collect();
    assert_eq!(lamps.len(), 32);
    assert!(lamps.iter().all(|w| *w >= px(2.0)), "{lamps:?}");
}

#[component]
fn Ends() -> impl IntoElement {
    analog_gauge().label("rail").labels(vec!["v".into(), WORDS.into(), WORDS.into()]).size(ely_nsh_shadcn::Size::Small)
}

#[test]
fn the_ends_of_a_scale_keep_to_their_sides() {
    let (app, _) = start_wide::<Ends>(PHONE);
    let ends = boxes(&app, WORDS);
    assert_eq!(ends.len(), 2);
    assert!(!cross(&ends[0], &ends[1]), "{ends:?}");
}

#[component]
fn Pads() -> impl IntoElement {
    let sizes = [ely_nsh_shadcn::Size::Small, ely_nsh_shadcn::Size::Default, ely_nsh_shadcn::Size::Large];
    view().children(sizes.map(|size| drum_pad().pads(vec![WORDS.into(); 4]).size(size)))
}

#[test]
fn a_pads_name_leaves_its_number_free() {
    let (app, _) = start_wide::<Pads>(PHONE);
    let names = boxes(&app, WORDS);
    let numbers: Vec<_> = ["1", "2", "3", "4"].iter().flat_map(|n| boxes(&app, n)).collect();
    assert_eq!((names.len(), numbers.len()), (12, 12));
    let crossed: Vec<_> = names.iter().flat_map(|a| numbers.iter().filter(move |b| cross(a, b)).map(move |b| (a, b))).collect();
    assert!(crossed.is_empty(), "{crossed:?}");
}

/// Knobs of one to twelve short names.
#[component]
fn Named() -> impl IntoElement {
    let sizes = [ely_nsh_shadcn::Size::Small, ely_nsh_shadcn::Size::Default, ely_nsh_shadcn::Size::Large];
    view().children((1..=12).flat_map(move |n| sizes.map(|size| stepped_knob().label("wave").positions((0..n).map(|i| format!("p{i}").into()).collect::<Vec<SharedString>>()).size(size))))
}

#[test]
fn a_touch_on_a_name_is_none_on_the_knob() {
    let (app, seen) = start_wide::<Named>(PHONE);
    assert!(app.screen().matches("label:p1").unwrap(), "no names around a knob");
    assert_eq!(shared_touches(&seen.lock().unwrap()), Vec::<String>::new());
}
