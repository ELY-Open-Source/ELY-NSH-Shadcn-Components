//! 0039 ColorSwatchPicker: ten theme swatches; a press chooses one and reports its index.

use ely_nsh_shadcn::color_swatch_picker;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let index = signal(0_u32);
    let names = ["ink", "primary", "accent", "alert", "t1", "t2", "t3", "t4", "t5", "off"].map(SharedString::from).to_vec();
    view()
        .child(color_swatch_picker().label("trace").names(names).on_change(move |i: &u32| index.set(*i)))
        .child(text(move || format!("index:{}", index.get())))
}

#[test]
fn a_press_chooses_a_swatch() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().count("role:radio").unwrap(), 10);
    app.press("label:t3").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("index:6"), "{:?}", app.screen().texts());
}
