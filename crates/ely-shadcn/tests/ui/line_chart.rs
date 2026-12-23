//! 0211 LineChart: the readout shows each series' last value; a finger on a phone and the keys on a desktop move the cross line and report the row.

use ely_nsh_shadcn::{LineChartVariant, line_chart};
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let names = |s: &str| s.split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view()
        .child(line_chart().label("level").series(names("pre line")).values(vec![vec![-12.0, -6.5, -9.0], vec![-20.0, -18.0, -15.5]]).ticks(names("a b c")).unit("dbfs").on_hover(move |i: &Option<u32>| said.set(format!("row {i:?}"))))
        .child(line_chart().label("room").series(names("bus")).values(vec![vec![3.0, 4.0]]).unit("db").variant(LineChartVariant::Area))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn readout_shows_last_values_and_a_finger_scrubs() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("-9.0 DBFS") && app.shows("-15.5 DBFS") && app.shows("4.0 DB"), "{:?}", app.screen().texts());
    app.drag_and_hold("id:scrub >> nth=0", point(px(-400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:row Some(0)") && app.shows("-12.0 DBFS") && app.shows("-20.0 DBFS"), "{:?}", app.screen().texts());
    app.drop_held().unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:row None") && app.shows("-9.0 DBFS"), "{:?}", app.screen().texts());
}

#[test]
fn keys_step_the_cross_line_on_a_desktop() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:row Some(0)") && app.shows("-12.0 DBFS"), "{:?}", app.screen().texts());
}
