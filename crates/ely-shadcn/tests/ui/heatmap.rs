//! 0219 Heatmap: names its rows and columns; a press or Space picks a cell and reports its place, the pointer and the arrow keys read one.

use ely_nsh_shadcn::{HeatmapVariant, heatmap};
use nsh_core::{AccessibilityRole, platform::Os, prelude::*};
use nsh_testing::DragOptions;

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(heatmap().label("grid").rows(names("r1 r2")).columns(names("c1 c2 c3")).values(vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.5]]).legend(names("cool hot")).on_select(move |i: &u32| said.set(format!("{i}"))))
        .child(heatmap().label("dots").rows(names("x")).columns(names("y")).values(vec![vec![1.0]]).variant(HeatmapVariant::Dots))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_picks_a_cell_and_its_value_stays() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("c3") && app.shows("r2") && app.shows("hot"), "{:?}", app.screen().texts());
    app.press("label:r2 c2 5.0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:4") && app.shows("r2 · c2") && app.shows("5.0"), "{:?}", app.screen().texts());
    assert!(app.screen().accessibility(Some("label:r2 c2 5.0")).unwrap().is_some_and(|c| c.selected && c.role == Some(AccessibilityRole::Cell)));
}

#[test]
fn the_arrows_read_cells_and_space_picks_one() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.shows("r1 · c1"), "the first key starts at the first cell: {:?}", app.screen().texts());
    for key in ["down", "right", "right", "right", "down"] {
        app.press_key(key).unwrap();
    }
    assert!(app.shows("r2 · c3") && app.shows("6.5") && app.shows("said:"), "the arrows stop at the edges: {:?}", app.screen().texts());
    app.press_key("space").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:5"), "{:?}", app.screen().texts());
}

#[test]
fn a_finger_drawn_over_it_reads_without_picking() {
    let (mut app, _) = start::<Probe>();
    app.drag_and_hold("role:grid[grid]", point(px(-300.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("r2 · c1") && app.shows("said:"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    let rows = signal(names("r1 r2"));
    view()
        .child(view().label("fewer").on_press(move || rows.set(names("r1"))).child(text("fewer")))
        .child(heatmap().label("gaps").rows(move || rows.get()).columns(names("c1 c2")).values(vec![vec![1.0], vec![f64::NAN, 3.0]]))
        .child(heatmap().label("none"))
}

#[test]
fn a_missing_value_shows_a_dash_and_a_row_that_goes_takes_its_pick_along() {
    let mut app = start_desktop::<Odd>();
    app.press("label:r1 c2 –").unwrap();
    assert!(app.settle());
    assert!(app.shows("r1 · c2") && app.shows("–"), "{:?}", app.screen().texts());
    app.press("label:r2 c2 3").unwrap();
    assert!(app.settle());
    assert!(app.shows("r2 · c2"), "{:?}", app.screen().texts());
    app.press("label:fewer").unwrap();
    assert!(app.settle());
    assert!(!app.shows("r2 · c2"), "{:?}", app.screen().texts());
}
