//! 0323 LedRing: a press steps the mode; the arrow keys step the level by one LED.

use ely_nsh_shadcn::led_ring;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            led_ring()
                .label("ring")
                .modes(vec!["SINGLE".into(), "FILL".into(), "SPREAD".into()])
                .value(0.5)
                .readout("{value}%")
                .on_mode(move |i: &u32| said.set(format!("mode {i}")))
                .on_change(move |v: &f32| said.set(format!("change {v:.2}"))),
        )
}

#[test]
fn press_steps_mode_and_keys_step_level() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:ring SINGLE 50%").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.57"), "{:?}", app.screen().texts());
}
