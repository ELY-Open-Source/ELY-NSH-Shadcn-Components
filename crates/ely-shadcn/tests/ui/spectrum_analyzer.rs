//! 0345 SpectrumAnalyzer: freeze and the mode keys report.

use ely_nsh_shadcn::spectrum_analyzer;
use nsh_core::{AccessibilityRole, MountItem, platform::Os, prelude::*};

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
                .bands(vec!["60".into(), "1k".into(), "16k".into()])
                .modes(vec!["Bars".into(), "Line".into()])
                .labels(vec!["Hz".into(), "Freeze".into(), "{freq} Hz · {db} dB".into()])
                .on_freeze(move |on: &bool| said.set(format!("freeze {on}")))
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn freeze_and_mode_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("text:Freeze").unwrap();
    assert!(app.shows("said:freeze true"), "{:?}", app.screen().texts());
    app.press("text:Line").unwrap();
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
}

/// Levels no band has beside two it can have, and what each reads.
const ODD: [(f32, &str); 6] = [(f32::INFINITY, "-60.0"), (f32::NAN, "-60.0"), (f32::NEG_INFINITY, "-60.0"), (5.0, "0.0"), (0.5, "-6.0"), (f32::MAX, "0.0")];

#[component]
fn Odd() -> impl IntoElement {
    spectrum_analyzer().label("fft").values(ODD.map(|o| o.0).to_vec()).labels(vec!["".into(), "".into(), "db {db}".into()])
}

#[test]
fn every_band_reads_a_level_it_can_have() {
    let (mut app, seen) = start::<Odd>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    for (level, db) in ODD {
        app.press_key("right").unwrap();
        assert!(app.settle());
        let said = seen.lock().unwrap().iter().rev().find_map(|item| match item {
            MountItem::ViewProps { props, .. } if props.accessibility.role == AccessibilityRole::Adjustable => props.accessibility.value.as_ref().and_then(|v| v.text.as_ref().map(|t| t.to_string())),
            _ => None,
        });
        assert!(app.shows(&format!("db {db}")), "{level} shows {:?}", app.screen().texts());
        assert_eq!(said, Some(format!("db {db}")), "{level}");
    }
}
