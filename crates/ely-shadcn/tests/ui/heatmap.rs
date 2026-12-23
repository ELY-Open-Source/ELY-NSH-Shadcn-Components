//! 0219 Heatmap: names its rows and columns; a press picks a cell and reports its place.

use ely_nsh_shadcn::{HeatmapVariant, heatmap};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(heatmap().label("grid").rows(names("r1 r2")).columns(names("c1 c2 c3")).values(vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).legend(names("cool hot")).on_select(move |i: &u32| said.set(format!("{i}"))))
        .child(heatmap().label("dots").rows(names("x")).columns(names("y")).values(vec![vec![1.0]]).variant(HeatmapVariant::Dots))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_picks_a_cell() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("c3") && app.shows("r2") && app.shows("hot"), "{:?}", app.screen().texts());
    app.press("label:r2 c2 5.0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:4") && app.shows("r2 · c2"), "{:?}", app.screen().texts());
}
