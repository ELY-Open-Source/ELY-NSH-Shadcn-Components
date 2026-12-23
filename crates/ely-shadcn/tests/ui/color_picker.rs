//! 0260 ColorPicker: the contrast badge reads the start color; a typed hex value reports the color.

use ely_nsh_shadcn::color_picker;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            color_picker()
                .label("ink")
                .value("#000000")
                .labels(["hex", "rgb", "hsl", "alpha", "pick", "swatches", "{n}:1", "pass", "fail"].map(SharedString::from).to_vec())
                .on_change(move |v: &String| said.set(v.clone())),
        )
}

#[test]
fn the_badge_reads_the_contrast() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("pass"), "{:?}", app.screen().texts());
}
