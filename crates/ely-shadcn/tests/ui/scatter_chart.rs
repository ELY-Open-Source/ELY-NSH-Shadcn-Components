//! 0217 ScatterChart: a finger or the keys read the nearest point; the event names its place in the list the app gave.

use ely_nsh_shadcn::{ScatterChartVariant, scatter_chart};
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::DragOptions;

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(scatter_chart().label("noise").series(names("a b")).points(vec![vec![1.0, 9.0, -80.0], vec![0.0, 2.0, -90.0, 1.0]]).units(names("db dbu")).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(scatter_chart().label("heat").series(names("a")).points(vec![vec![0.0, 1.0, 2.0, 5.0], vec![0.0, 3.0, 4.5, 7.25]]).units(names("s kb runs")).variant(ScatterChartVariant::Bubble))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_finger_reads_the_nearest_point() {
    let (mut app, _) = start::<Probe>();
    app.drag_and_hold("id:scrub >> nth=0", point(px(-400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:Some(1)") && app.shows("2 db · −90 dbu"), "{:?}", app.screen().texts());
    app.drop_held().unwrap();
    assert!(app.settle());
    assert!(app.shows("said:None"), "{:?}", app.screen().texts());
}

#[test]
fn the_keys_go_through_the_points_from_left_to_right() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.shows("said:Some(1)"), "{:?}", app.screen().texts());
    app.press_key("right").unwrap();
    assert!(app.shows("said:Some(0)") && app.shows("9 db · −80 dbu"), "{:?}", app.screen().texts());
}

#[test]
fn a_bubble_reads_its_size_too() {
    let (mut app, _) = start::<Probe>();
    app.drag_and_hold("id:scrub >> nth=1", point(px(400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("3 s · 4.5 kb · 7.25 runs"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    view()
        .child(scatter_chart().label("broken").series(names("a")).points(vec![vec![], vec![0.0, 1.0], vec![-1.0, 1.0, 1.0], vec![0.0, f64::NAN, 1.0], vec![2.0, 5.0, 6.0], vec![f64::INFINITY, 7.0, 7.0], vec![1e15, 8.0, 8.0]]))
        .child(scatter_chart().label("none"))
}

#[test]
fn points_without_a_place_are_left_out() {
    let mut app = start_desktop::<Odd>();
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle());
    assert!(app.shows("5 · 6"), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.contains("NaN")), "{:?}", app.screen().texts());
}
