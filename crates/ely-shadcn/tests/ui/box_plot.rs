//! 0223 BoxPlot: a finger on a phone picks a group and the readout gives its five numbers, the outlier left past the whisker.

use ely_nsh_shadcn::{BoxPlotVariant, box_plot};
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
        .child(box_plot().label("spread").groups(names("ch1 ch2")).values(vec![vec![1.0, 2.0, 3.0, 4.0, 5.0, 40.0], vec![2.0, 4.0]]).unit("mv").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(box_plot().label("dots").groups(names("a")).values(vec![vec![1.0, 2.0]]).variant(BoxPlotVariant::Points))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_finger_reads_a_group() {
    let (mut app, _) = start::<Probe>();
    app.drag_and_hold("id:scrub >> nth=0", point(px(-400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:Some(0)") && app.shows("3.5") && app.shows("5.0") && !app.shows("40.0") && app.shows("mv"), "{:?}", app.screen().texts());
}
