//! 0302 EndlessEncoder: the parameters show; the up arrow steps to the next one.

use ely_nsh_shadcn::endless_encoder;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            endless_encoder()
                .label("dial")
                .items(vec!["cut".into(), "reso".into(), "drive".into()])
                .readout("value: {value}")
                .on_change(move |i: &u32| said.set(format!("change {i}"))),
        )
}

#[test]
fn up_steps_to_the_next_item() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("VALUE: CUT"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1"), "{:?}", app.screen().texts());
    assert!(app.shows("VALUE: RESO"), "{:?}", app.screen().texts());
}
