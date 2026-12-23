//! 0051 Slider: keys move the thumb by its step and the readout follows; a range moves each end alone.

use ely_nsh_shadcn::{SliderVariant, slider};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(Vec::<f64>::new());
    view()
        .p(px(40.0))
        .child(slider().label("level").value(vec![50.0]).format("{value}%").on_change(move |v: &Vec<f64>| value.set(v.clone())))
        .child(slider().label("band").value(vec![20.0, 60.0]).thumbs(vec!["low".into(), "high".into()]).variant(SliderVariant::Range).on_change(move |v: &Vec<f64>| value.set(v.clone())))
        .child(text(move || format!("value:{:?}", value.get())))
}

#[test]
fn keys_move_the_thumb_and_its_readout() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    assert!(app.shows("50%"));
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:[51.0]"), "{:?}", app.screen().texts());
    assert!(app.shows("51%"));
}

#[test]
fn its_readout_reads_on_one_line() {
    let (app, _) = start::<Probe>();
    let tag = app.screen().layout_nodes().into_iter().find_map(|n| n.text.filter(|t| t.text.text == "50%").map(|_| n.bounds)).expect("the readout shows");
    assert!(tag.size.height.0 < 2.0 * ely_nsh_shadcn::tokens::text::CAPTION.line_height.0, "the readout wraps: {tag:?}");
}

#[test]
fn a_range_moves_one_end() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..3 {
        app.press_key("tab").unwrap();
    }
    app.press_key("left").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:[20.0, 59.0]"), "{:?}", app.screen().texts());
}
