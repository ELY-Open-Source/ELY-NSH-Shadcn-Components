//! 0306 Crossfader: the arrow keys move the fader; a curve key reports its index.

use ely_nsh_shadcn::crossfader;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            crossfader()
                .label("bus")
                .labels(vec!["deck a".into(), "deck b".into(), "center".into()])
                .curves(vec!["smooth".into(), "sharp".into()])
                .on_change(move |v: &f32| said.set(format!("change {v:.2}")))
                .on_curve(move |i: &u32| said.set(format!("curve {i}"))),
        )
}

#[test]
fn keys_move_and_curves_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.05"), "{:?}", app.screen().texts());
    app.press("label:sharp").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:curve 1"), "{:?}", app.screen().texts());
}
