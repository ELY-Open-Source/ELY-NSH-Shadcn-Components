//! 0260 ColorPicker: the badge reads the contrast; a swatch reports its color in the form shown; the form button goes through the forms.

use ely_nsh_shadcn::{ColorPickerVariant, color_picker};
use nsh_core::prelude::*;

use crate::start;

const LABELS: [&str; 9] = ["hex", "rgb", "hsl", "alpha", "pick", "swatches", "{n}:1", "pass", "fail"];

fn picker(value: &'static str, variant: ColorPickerVariant) -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(color_picker().label("ink").value(value).labels(LABELS.map(SharedString::from).to_vec()).variant(variant).on_change(move |v: &String| said.set(v.clone())))
}

#[component]
fn Black() -> impl IntoElement {
    picker("#000000", ColorPickerVariant::Panel)
}

#[component]
fn Yellow() -> impl IntoElement {
    picker("#ffff00", ColorPickerVariant::Compact)
}

#[component]
fn NoColor() -> impl IntoElement {
    picker("no color", ColorPickerVariant::Panel)
}

#[test]
fn the_badge_reads_the_contrast() {
    let (app, _) = start::<Black>();
    assert!(app.shows("21.0:1") && app.shows("pass"), "{:?}", app.screen().texts());
    let (app, _) = start::<Yellow>();
    assert!(app.shows("fail") && !app.screen().matches("label:alpha").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn a_swatch_reports_its_color_in_the_form_shown() {
    let (mut app, _) = start::<Black>();
    app.press("label:ink hex").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:#2563eb").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:rgb(37 99 235)"), "{:?}", app.screen().texts());
}

#[test]
fn a_value_that_is_no_color_starts_at_the_primary() {
    assert!(start::<NoColor>().0.shows("pass"));
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::color_picker().label("accent")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
