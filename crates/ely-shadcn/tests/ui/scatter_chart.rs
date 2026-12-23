//! 0217 ScatterChart: a finger on a phone picks the point nearest along x and the readout gives its series, x and y.

use ely_nsh_shadcn::{ScatterChartVariant, scatter_chart};
use nsh_core::prelude::*;
use nsh_testing::DragOptions;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(scatter_chart().label("noise").series(names("a b")).points(vec![vec![1.0, 9.0, -80.0], vec![0.0, 2.0, -90.0, 1.0]]).units(names("db dbu")).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(scatter_chart().label("heat").series(names("a")).points(vec![vec![0.0, 1.0, 2.0, 5.0]]).variant(ScatterChartVariant::Bubble))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_finger_reads_the_nearest_point() {
    let (mut app, _) = start::<Probe>();
    app.drag_and_hold("id:scrub >> nth=0", point(px(-400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:Some(1)") && app.shows("2.0 db · -90.0 dbu"), "{:?}", app.screen().texts());
}
