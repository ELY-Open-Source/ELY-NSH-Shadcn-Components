//! 0341 LoopBrace: the readout shows the loop; with the body focused the arrow keys move it.

use ely_nsh_shadcn::loop_brace;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            loop_brace()
                .label("loop")
                .values(vec![0, 4])
                .labels(vec!["IN".into(), "OUT".into(), "BAR {start}–{end}".into(), "{n} BARS".into()])
                .on_change(move |ely_nsh_shadcn::LoopBraceEvent::Change(s, e): &ely_nsh_shadcn::LoopBraceEvent| said.set(format!("change {s} {e}"))),
        )
}

#[test]
fn keys_move_the_loop() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("BAR 1–4") && app.shows("4 BARS"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1 5") && app.shows("BAR 2–5"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    ely_nsh_shadcn::loop_brace().label("loop")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[test]
fn a_screen_reader_can_read_and_step_it() {
    let (_, seen) = crate::start::<Bare>();
    assert_eq!(crate::stuck_adjustables(&seen.lock().unwrap()), Vec::<String>::new());
}

#[component]
fn Late() -> impl IntoElement {
    loop_brace().label("loop").values(vec![8, 12])
}

#[test]
fn a_number_under_a_handle_is_left_out_whole() {
    let (app, _) = crate::start_wide::<Late>(px(390.0));
    assert!(app.shows("5") && app.shows("9") && !app.shows("13"), "{:?}", app.screen().texts());
}
