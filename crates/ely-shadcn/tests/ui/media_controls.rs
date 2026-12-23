//! 0243 MediaControls: the play key, the skip keys and settings report.

use ely_nsh_shadcn::{MediaControlsVariant, media_controls};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(media_controls().label("transport").at(30.0).duration(120.0).labels(names("play pause back fwd set rail")).on_play(move |p: &bool| said.set(format!("play {p}"))).on_seek(move |t: &f64| said.set(format!("seek {t}"))).on_settings(move || said.set("settings".into())))
        .child(media_controls().label("float").variant(MediaControlsVariant::Float))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_report() {
    let (mut app, _) = start::<Probe>();
    app.press("label:play").unwrap();
    assert!(app.shows("said:play true"));
    app.press("label:fwd").unwrap();
    assert!(app.shows("said:seek 40") && app.shows("00:40"), "{:?}", app.screen().texts());
    app.press("label:back").unwrap();
    assert!(app.shows("said:seek 30"));
    app.press("label:set").unwrap();
    assert!(app.shows("said:settings"));
}
