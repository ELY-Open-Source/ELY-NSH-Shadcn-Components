//! 0353 DevicePanel: the header shows model and serial; the power key reports and shows standby.

use ely_nsh_shadcn::device_panel;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            device_panel()
                .label("deck")
                .value(42)
                .labels(vec!["ELY-01".into(), "SN {n}".into(), "Toggle power".into(), "STANDBY".into()])
                .on_power(move |on: &bool| said.set(format!("power {on}")))
                .child(text("body")),
        )
}

#[test]
fn power_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("ELY-01") && app.shows("SN 000042") && app.shows("body"), "{:?}", app.screen().texts());
    app.press("label:Toggle power").unwrap();
    assert!(app.shows("said:power false"), "{:?}", app.screen().texts());
}
