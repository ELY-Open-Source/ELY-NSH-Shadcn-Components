//! 0309 TouchStrip: the arrow keys nudge the strip; pitch mode recenters it.

use ely_nsh_shadcn::touch_strip;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            touch_strip()
                .label("ribbon")
                .modes(vec!["pitch".into(), "mod".into()])
                .labels(vec!["hold".into(), "{value}%".into()])
                .mode(1)
                .on_change(move |v: &f32| said.set(format!("change {v:.2}")))
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn keys_nudge_and_pitch_recenters() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..4 {
        app.press_key("tab").unwrap();
    }
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.02"), "{:?}", app.screen().texts());
    app.press("label:pitch").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.50"), "{:?}", app.screen().texts());
    assert!(app.shows("+0%"), "{:?}", app.screen().texts());
}
