//! 0261 CurveEditor: a preset reports its points; a point moves with the arrow keys.

use ely_nsh_shadcn::curve_editor;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            curve_editor()
                .label("response")
                .presets(["linear", "soft", "hard", "s", "inverse"].map(SharedString::from).to_vec())
                .labels(["in", "out", "add", "remove", "point {n}"].map(SharedString::from).to_vec())
                .on_change(move |p: &Vec<f64>| said.set(format!("{} points {:.2} {:.2}", p.len() / 2, p[0], p[1]))),
        )
}

#[test]
fn a_preset_and_the_keys_report_points() {
    let (mut app, _) = start::<Probe>();
    app.press("text:hard").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:3 points 0.00 0.00"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:3 points 0.00 0.01"), "{:?}", app.screen().texts());
}
