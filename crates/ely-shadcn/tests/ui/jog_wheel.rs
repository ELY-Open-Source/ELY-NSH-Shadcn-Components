//! 0308 JogWheel: the arrow keys step a frame; the mode key switches to scrub.

use ely_nsh_shadcn::jog_wheel;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            jog_wheel()
                .label("jog")
                .modes(vec!["jog".into(), "scrub".into()])
                .readout("frame {value}")
                .on_change(move |f: &u32| said.set(format!("change {f}")))
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn keys_step_and_mode_switches() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1"), "{:?}", app.screen().texts());
    app.press("label:scrub").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
}
