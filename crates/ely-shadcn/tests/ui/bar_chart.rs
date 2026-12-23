//! 0213 BarChart: the readout gives each series' last value; the keys pick a category; a histogram counts samples into ranges.

use ely_nsh_shadcn::{BarChartVariant, bar_chart};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(bar_chart().label("draw").series(names("five twelve")).values(vec![vec![3.0, 4.0], vec![7.0, 8.5]]).categories(names("one two")).unit("ma").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(bar_chart().label("rails").series(names("a b")).values(vec![vec![1.0], vec![2.0]]).variant(BarChartVariant::Stacked))
        .child(bar_chart().label("jitter").values(vec![vec![0.0, 1.0, 1.5, 8.0]]).unit("ps").variant(BarChartVariant::Histogram))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn readout_keys_and_bins() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("4.0 ma") && app.shows("8.5 ma") && app.shows("0–1"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(0)") && app.shows("one") && app.shows("3.0 ma"), "{:?}", app.screen().texts());
}
