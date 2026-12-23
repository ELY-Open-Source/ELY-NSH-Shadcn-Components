//! 0244 CameraCapture: without a feed the plate shows; the flash key cycles and the shutter counts frames.

use ely_nsh_shadcn::{CameraCaptureVariant, camera_capture};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("shoot flip on off auto none line");
    view()
        .w(px(200.0))
        .child(camera_capture().label("finder").labels(names("a b c d e nocam plug")))
        .child(camera_capture().label("live").src("cam.m3u8").labels(labels).variant(CameraCaptureVariant::Scan).on_capture(move || said.set("shot".into())).on_flash(move |m: &u32| said.set(format!("flash {m}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn flash_cycles_and_the_shutter_counts() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("nocam") && app.shows("plug"), "{:?}", app.screen().texts());
    app.press("label:off").unwrap();
    assert!(app.shows("said:flash 1"));
    assert!(!app.shows("1"), "no count before the first shot: {:?}", app.screen().texts());
    app.press("label:shoot").unwrap();
    assert!(app.shows("said:shot") && app.shows("1"), "{:?}", app.screen().texts());
    app.press("label:shoot").unwrap();
    assert!(app.shows("2"), "{:?}", app.screen().texts());
}
