//! 0261 CurveEditor: a preset reports its points; a point moves by the keys in hundredths and goes by the button; the ends stay.

use ely_nsh_shadcn::curve_editor;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

fn editor(points: Vec<f64>) -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            curve_editor()
                .label("response")
                .points(points)
                .presets(["linear", "in", "out", "s", "knee"].map(SharedString::from).to_vec())
                .labels(["x", "y", "add", "remove", "point {n}"].map(SharedString::from).to_vec())
                .on_change(move |p: &Vec<f64>| said.set(format!("{p:?}"))),
        )
}

#[component]
fn Empty() -> impl IntoElement {
    editor(vec![])
}

#[component]
fn Broken() -> impl IntoElement {
    editor(vec![1.0, 1.0, f64::NAN, 0.5, 0.333, 0.2, -4.0, 0.0, 9.0])
}

#[test]
fn a_preset_and_the_keys_report_points() {
    let (mut app, _) = start::<Empty>();
    app.press("text:out").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[0.0, 0.0, 0.5, 0.8, 1.0, 1.0]"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    for key in ["up", "up", "right"] {
        app.press_key(key).unwrap();
    }
    assert!(app.settle());
    assert!(app.shows("said:[0.0, 0.0, 0.51, 0.82, 1.0, 1.0]") && app.shows("x 0.51 · y 0.82"), "{:?}", app.screen().texts());
    app.press_key("delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[0.0, 0.0, 1.0, 1.0]"), "{:?}", app.screen().texts());
}

#[test]
fn a_point_goes_in_and_out_by_the_buttons_and_the_ends_stay() {
    let (mut app, _) = start::<Empty>();
    assert!(!app.screen().enabled("label:remove").unwrap());
    app.press("label:add").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[0.0, 0.0, 0.5, 0.5, 1.0, 1.0]"), "{:?}", app.screen().texts());
    app.press("label:remove").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[0.0, 0.0, 1.0, 1.0]") && !app.screen().enabled("label:remove").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn points_out_of_order_out_of_range_or_unfinished_make_a_curve() {
    let (app, _) = start::<Broken>();
    let point = |n: u32| app.screen().accessibility(Some(&format!("label:point {n}"))).unwrap().unwrap().value.unwrap_or_default();
    assert_eq!([point(1), point(2), point(3)], ["0.00, 0.00", "0.33, 0.20", "1.00, 1.00"]);
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::curve_editor().label("ease")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}

#[test]
fn a_screen_reader_can_read_and_step_its_points() {
    let (_, seen) = crate::start::<Wordless>();
    assert_eq!(crate::stuck_adjustables(&seen.lock().unwrap()), Vec::<String>::new());
}
