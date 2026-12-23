//! 0220 RadarChart: a measure picked by its name, or by the keys, reads each series.

use ely_nsh_shadcn::{RadarChartVariant, radar_chart};
use nsh_core::{platform::Os, prelude::*};

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(radar_chart().label("bench").axes(names("gain noise thd")).series(names("u1 u4")).values(vec![vec![3.0, 2.0, 1.0], vec![1.0, 2.5, 3.0]]).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(radar_chart().label("plain").axes(names("a b c")).series(names("s")).values(vec![vec![1.0, 1.0, 1.0]]).variant(RadarChartVariant::Outline))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_name_picks_its_measure_and_lets_it_go() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("u1") && app.shows("u4") && !app.shows("2.5"), "{:?}", app.screen().texts());
    app.press("label:noise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && app.shows("2.0") && app.shows("2.5"), "{:?}", app.screen().texts());
    app.press("label:noise").unwrap();
    assert!(app.shows("said:None"), "{:?}", app.screen().texts());
}

#[test]
fn the_keys_go_round_the_measures() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("end").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Some(2)") && app.shows("1.0") && app.shows("3.0"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    view()
        .child(radar_chart().label("short").axes(names("a b c d")).series(names("one two")).values(vec![vec![1.0], vec![]]))
        .child(radar_chart().label("none"))
}

#[test]
fn a_missing_value_shows_a_dash() {
    let mut app = start_desktop::<Odd>();
    app.press("label:c").unwrap();
    assert!(app.settle());
    assert!(app.shows("–") && app.shows("one") && !app.shows("two"), "{:?}", app.screen().texts());
}
