//! 0343 Waveform: the time shows the playhead; the zoom buttons report the zoom.

use ely_nsh_shadcn::waveform;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let peaks: Vec<f32> = (0..64).map(|i| (i as f32 * 0.4).sin().abs()).collect();
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            waveform()
                .label("clip")
                .peaks(peaks)
                .value(2.0)
                .duration(10.0)
                .labels(vec!["Playhead at {time}".into(), "Selection {start}–{end}".into(), "zoom in".into(), "zoom out".into()])
                .on_zoom(move |z: &u32| said.set(format!("zoom {z}"))),
        )
}

#[test]
fn time_and_zoom_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("00:02"), "{:?}", app.screen().texts());
    app.press("label:zoom in").unwrap();
    assert!(app.shows("said:zoom 2"), "{:?}", app.screen().texts());
    app.press("label:zoom out").unwrap();
    assert!(app.shows("said:zoom 1"), "{:?}", app.screen().texts());
}
