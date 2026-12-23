//! 0157 KpiStrip: each name sits over its reading; screen readers hear them as one; wide readings take fewer cells a row.

use ely_nsh_shadcn::kpi_strip;
use nsh_core::prelude::*;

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
    assert!(app.shows("48K") && app.screen().matches("label:lag 2 ms").unwrap(), "{:?}", app.screen().texts());
    app.press("BUMP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("96K") && app.screen().matches("label:lag 1 ms").unwrap(), "{:?}", app.screen().texts());
}
