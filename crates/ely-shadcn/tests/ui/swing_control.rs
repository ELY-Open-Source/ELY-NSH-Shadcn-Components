//! 0338 SwingControl: the readout counts the swing; the grid selector reports.

use ely_nsh_shadcn::swing_control;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            swing_control()
                .label("swing")
                .value(0.5)
                .grids(vec!["1/8".into(), "1/16".into()])
                .labels(vec!["{value}%".into(), "Straight".into(), "Grid".into()])
                .on_grid(move |i: &u32| said.set(format!("grid {i}"))),
        )
}

#[test]
fn readout_and_grid() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("63%"), "{:?}", app.screen().texts());
    app.press("text:1/16").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:grid 1"), "{:?}", app.screen().texts());
}
