//! 0345 SpectrumAnalyzer: freeze and the mode keys report.

use ely_nsh_shadcn::spectrum_analyzer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            spectrum_analyzer()
                .label("fft")
                .values(vec![0.4, 0.7, 0.9, 0.6, 0.5, 0.3, 0.2, 0.1])
                .bands(vec!["60".into(), "1K".into(), "16K".into()])
                .modes(vec!["BARS".into(), "LINE".into()])
                .labels(vec!["HZ".into(), "FREEZE".into(), "{freq} HZ // {db} DB".into()])
                .on_freeze(move |on: &bool| said.set(format!("freeze {on}")))
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn freeze_and_mode_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("text:FREEZE").unwrap();
    assert!(app.shows("said:freeze true"), "{:?}", app.screen().texts());
    app.press("text:LINE").unwrap();
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
}
