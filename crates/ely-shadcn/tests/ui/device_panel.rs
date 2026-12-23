//! 0353 DevicePanel: the header shows model and serial; the power button reports and shows standby while off.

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
                .labels(vec!["Vektor".into(), "Serial {n}".into(), "Toggle power".into(), "Standby".into()])
                .on_power(move |on: &bool| said.set(format!("power {on}")))
                .child(text("body")),
        )
}

#[test]
fn power_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Vektor") && app.shows("Serial 000042") && app.shows("body") && !app.shows("Standby"), "{:?}", app.screen().texts());
    app.press("label:Toggle power").unwrap();
    assert!(app.shows("said:power false") && app.shows("Standby"), "{:?}", app.screen().texts());
    app.press("label:Toggle power").unwrap();
    assert!(app.shows("said:power true") && !app.shows("Standby"), "{:?}", app.screen().texts());
}
