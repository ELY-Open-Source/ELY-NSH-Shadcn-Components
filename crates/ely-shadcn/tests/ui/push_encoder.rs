//! 0312 PushEncoder: turning steps the window; Enter loads the option.

use ely_nsh_shadcn::push_encoder;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            push_encoder()
                .label("preset")
                .options(vec!["init".into(), "drum".into(), "tape".into()])
                .labels(vec!["load".into(), "active: {value}".into()])
                .on_change(move |i: &u32| said.set(format!("change {i}")))
                .on_push(move |i: &u32| said.set(format!("push {i}"))),
        )
}

#[test]
fn up_steps_and_enter_loads() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:push 1"), "{:?}", app.screen().texts());
}
