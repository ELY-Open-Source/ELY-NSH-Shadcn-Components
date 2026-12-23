//! 0213 BarChart: totals stand beside the title, the keys read a category, a histogram counts samples into exact ranges, and series keep their places.

use ely_nsh_shadcn::{BarChartVariant, bar_chart};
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
        .child(bar_chart().label("draw").series(names("five twelve")).values(vec![vec![3.0, 4.0], vec![7.0, 8.5]]).categories(names("one two")).unit("ma").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(bar_chart().label("rails").series(names("a b")).values(vec![vec![1.0], vec![2.0]]).variant(BarChartVariant::Stacked))
        .child(bar_chart().label("jitter").series(names("runs")).values(vec![vec![0.0, 1.0, 1.5, 8.0]]).unit("ps").variant(BarChartVariant::Histogram).on_hover(move |i: &Option<u32>| said.set(format!("bin {i:?}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn totals_show_and_the_keys_read_a_category() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("7.0 ma") && app.shows("15.5 ma") && app.shows("4 runs"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(0)") && app.shows("one") && app.shows("3.0 ma") && app.shows("7.0 ma"), "{:?}", app.screen().texts());
}

#[test]
fn a_histogram_counts_into_ranges_with_exact_ends() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("0–1") && app.shows("4–5"), "{:?}", app.screen().texts());
    app.drag_and_hold("id:scrub >> nth=2", point(px(400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:bin Some(7)") && app.shows("7–8 ps") && app.shows("1 runs"), "the greatest sample is in the last range: {:?}", app.screen().texts());
    app.drag_and_hold("id:scrub >> nth=2", point(px(-400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:bin Some(0)") && app.shows("0–1 ps"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    let first = signal(vec![2.0, -3.0]);
    view()
        .child(view().label("hide").on_press(move || first.set(vec![])).child(text("hide")))
        .child(view().label("show").on_press(move || first.set(vec![2.0, -3.0])).child(text("show")))
        .child(bar_chart().label("mixed").series(names("up down")).values(move || vec![first.get(), vec![5.0, f64::NAN]]).categories(names("x y")))
        .child(bar_chart().label("none"))
        .child(bar_chart().label("same").values(vec![vec![4.0, 4.0, 4.0]]).variant(BarChartVariant::Histogram))
        .child(bar_chart().label("empty").variant(BarChartVariant::Histogram))
}

#[test]
fn a_hidden_series_leaves_its_name_and_comes_back() {
    let mut app = start_desktop::<Odd>();
    assert!(app.shows("up") && app.shows("−1") && app.shows("down") && app.shows("5"), "{:?}", app.screen().texts());
    app.press("label:hide").unwrap();
    assert!(app.settle());
    assert!(!app.shows("up") && app.shows("down"), "{:?}", app.screen().texts());
    app.press("label:show").unwrap();
    assert!(app.settle());
    assert!(app.shows("up") && app.shows("−1"), "{:?}", app.screen().texts());
}

#[test]
fn one_repeated_sample_is_one_range_and_no_sample_none() {
    let app = start_desktop::<Odd>();
    assert!(app.shows("4–5") && !app.shows("5–6"), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.contains("NaN") || t.contains("inf")), "{:?}", app.screen().texts());
}
