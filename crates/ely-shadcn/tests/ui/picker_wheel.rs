//! 0297 PickerWheel: the options show; the arrow keys step the focused column.

use ely_nsh_shadcn::picker_wheel;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            picker_wheel()
                .label("picker")
                .names(vec!["preset".into(), "unit".into()])
                .columns(vec![vec!["sine".into(), "drum".into(), "tape".into()], vec!["bpm".into(), "ms".into()]])
                .values(vec![0, 1])
                .on_change(move |ely_nsh_shadcn::PickerWheelEvent::Change(c, i): &ely_nsh_shadcn::PickerWheelEvent| said.set(format!("change {c} {i}"))),
        )
}

#[test]
fn arrow_keys_step_a_column() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("tape"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 1"), "{:?}", app.screen().texts());
}
