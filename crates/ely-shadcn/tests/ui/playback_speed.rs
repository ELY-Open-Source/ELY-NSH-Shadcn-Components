//! 0240 PlaybackSpeed: a segment picks a rate, the readout follows and the normal tag leaves; the ruler steps a quarter per key.

use ely_nsh_shadcn::{PlaybackSpeedVariant, playback_speed};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .p(px(40.0))
        .child(playback_speed().label("speed").normal("normal").on_change(move |r: &f64| said.set(format!("rate {r}"))))
        .child(playback_speed().label("ruler").normal("normal").variant(PlaybackSpeedVariant::Slider).on_change(move |r: &f64| said.set(format!("ruler {r}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_segment_picks_a_rate() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("normal"), "{:?}", app.screen().texts());
    app.press("label:1.5×").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:rate 1.5"), "{:?}", app.screen().texts());
}

#[test]
fn the_ruler_steps_a_quarter() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..8 {
        app.press_key("tab").unwrap();
    }
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:ruler 1.25"), "{:?}", app.screen().texts());
}
