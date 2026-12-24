//! 0157 KpiStrip: each name sits over its figure; screen readers hear them as one; wide figures take fewer cells a row.

use ely_nsh_shadcn::kpi_strip;
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let values = signal(vec![SharedString::from("48k"), SharedString::from("2 ms")]);
    view()
        .child(kpi_strip().label("bus").items(vec!["rate".into(), "lag".into()]).values(values))
        .child(kpi_strip().label("ledger").items(vec!["gross".into(), "net".into(), "fees".into()]).values(vec!["1,284,551.20".into(), "1,190,004.75".into(), "94,546.45".into()]))
        .child(ely_nsh_shadcn::button().label("bump").on_press(move || values.set(vec!["96k".into(), "1 ms".into()])))
}

#[test]
fn readings_follow_their_values() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("48k") && app.screen().matches("label:lag 2 ms").unwrap(), "{:?}", app.screen().texts());
    app.press("bump").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("96k") && app.screen().matches("label:lag 1 ms").unwrap(), "{:?}", app.screen().texts());
}

/// The top of the cell `label`.
fn top(app: &Headless, label: &str) -> f32 {
    app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds.origin.y.0
}

#[test]
fn figures_too_wide_for_one_row_take_more() {
    let (app, _) = start::<Probe>();
    assert_eq!(top(&app, "rate 48k"), top(&app, "lag 2 ms"));
    assert_eq!(top(&app, "gross 1,284,551.20"), top(&app, "net 1,190,004.75"));
    assert!(top(&app, "net 1,190,004.75") < top(&app, "fees 94,546.45"), "three figures of 12 digits share a phone's row");
}

#[component]
fn Short() -> impl IntoElement {
    view().child(kpi_strip().label("bus").items(vec!["rate".into(), "lag".into()]).values(vec!["48k".into()])).child(kpi_strip().label("none"))
}

#[test]
fn a_name_without_a_figure_keeps_its_cell() {
    let (app, _) = start::<Short>();
    assert!(app.shows("lag") && app.screen().matches("label:lag").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Nameless() -> impl IntoElement {
    let bus = |items: &[&'static str], values: &[&'static str]| {
        let list = |l: &[&'static str]| l.iter().map(|w| SharedString::from(*w)).collect::<Vec<_>>();
        kpi_strip().label("bus").items(list(items)).values(list(values))
    };
    view().child(bus(&["rate", "lag", " "], &["48k", "2 ms", "1,284,551,284,551.20"])).child(bus(&["gain", "pan"], &["6", "0", "1,284,551,284,551.20"]))
}

#[test]
fn a_figure_without_a_name_takes_no_width() {
    let (app, _) = start::<Nameless>();
    assert_eq!(top(&app, "rate 48k"), top(&app, "lag 2 ms"));
    assert_eq!(top(&app, "gain 6"), top(&app, "pan 0"));
}
