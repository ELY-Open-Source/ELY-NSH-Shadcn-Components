//! 0220 RadarChart: an axis name picks its spoke and the readout gives each series' value on it.

use ely_nsh_shadcn::{RadarChartVariant, radar_chart};
use nsh_core::prelude::*;

use crate::start;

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
fn an_axis_name_picks_its_spoke() {
    let (mut app, _) = start::<Probe>();
    app.press("label:noise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && app.shows("2.0") && app.shows("2.5") && app.shows("noise"), "{:?}", app.screen().texts());
}
