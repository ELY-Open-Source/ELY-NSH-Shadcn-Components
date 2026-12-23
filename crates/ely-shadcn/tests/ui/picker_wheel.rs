//! 0297 PickerWheel: the options show; the arrow keys, Home and End step the focused column; an index past the options is the last one.

use ely_nsh_shadcn::{PickerWheelEvent, picker_wheel};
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
                .values(vec![0, 9])
                .on_change(move |PickerWheelEvent::Change(c, i): &PickerWheelEvent| said.set(format!("change {c} {i}"))),
        )
}

#[test]
fn keys_step_a_column() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("tape"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    for (key, index) in [("down", 1), ("end", 2), ("down", 2), ("home", 0)] {
        app.press_key(key).unwrap();
        assert!(app.settle());
        assert!(app.shows(&format!("said:change 0 {index}")), "{key}: {:?}", app.screen().texts());
    }
}

#[test]
fn an_index_past_the_options_is_the_last_one() {
    let (app, _) = start::<Probe>();
    let node = app.screen().accessibility(Some("label:unit")).unwrap().unwrap();
    assert!(format!("{:?}", node.value).contains("ms"), "{:?}", node.value);
}
