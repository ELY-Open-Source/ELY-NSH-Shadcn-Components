//! 0333 Keyboard: a key plays and releases its note; the octave key shifts the keys.

use ely_nsh_shadcn::keyboard;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            keyboard()
                .label("keys")
                .labels(vec!["OCT {n}".into(), "down".into(), "up".into(), "HOLD".into()])
                .on_note_on(move |p: &u32| said.set(format!("on {p}")))
                .on_note_off(move |p: &u32| said.set(format!("off {p}")))
                .on_octave(move |o: &u32| said.set(format!("octave {o}"))),
        )
}

#[test]
fn keys_play_and_octave_shifts() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("OCT 4"), "{:?}", app.screen().texts());
    app.press("label:E4").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:on 64") || app.shows("said:off 64"), "{:?}", app.screen().texts());
    app.press("label:up").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:octave 5") && app.shows("OCT 5"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:C5").unwrap());
}

#[component]
fn Bare() -> impl IntoElement {
    keyboard().label("keys")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Moved() -> impl IntoElement {
    let (said, value) = (signal(String::new()), signal(4u32));
    set_timeout(std::time::Duration::from_millis(300), move || value.set(5));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(keyboard().label("keys").value(move || value.get()).on_note_on(move |p: &u32| said.update(|s| s.push_str(&format!(" on {p}")))).on_note_off(move |p: &u32| said.update(|s| s.push_str(&format!(" off {p}")))))
        .child(nsh_base::button().accessibility_label("after").h(px(44.0)).w(px(44.0)))
}

#[test]
fn a_held_key_lets_its_own_note_go_after_the_octave_moved() {
    let (mut app, _) = crate::start_on::<Moved>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.drag_and_hold("label:C4", point(px(0.0), px(0.0)), nsh_testing::DragOptions::default()).unwrap();
    app.run_for(std::time::Duration::from_millis(1000)).unwrap();
    app.drop_held().unwrap();
    app.run_for(std::time::Duration::from_millis(100)).unwrap();
    // The driver ends a held press as a key would, which strikes once more; a real finger does not.
    assert!(app.screen().texts().iter().any(|t| t.starts_with("said: on 60 off 60")), "{:?}", app.screen().texts());
}

#[test]
fn a_typed_note_ends_though_the_focus_left() {
    let (mut app, _) = crate::start_on::<Moved>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.pause_clock().unwrap();
    app.press_key("tab").unwrap();
    app.press_key("a").unwrap();
    app.press_key("tab").unwrap();
    app.run_for(std::time::Duration::from_millis(1000)).unwrap();
    assert!(app.shows("said: on 60 off 60"), "{:?}", app.screen().texts());
}

#[component]
fn Heard() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(keyboard().label("keys").on_note_on(move |p: &u32| said.update(|s| s.push_str(&format!(" on {p}")))).on_note_off(move |p: &u32| said.update(|s| s.push_str(&format!(" off {p}")))))
}

#[test]
fn a_held_key_lets_its_note_go_after_the_width_changed() {
    for (key, pitch, from, to, keys) in [("C4", 60, 390.0, 1000.0, 25), ("C4", 60, 1000.0, 390.0, 13), ("C6", 84, 1000.0, 390.0, 13)] {
        let size = |wide: f32| nsh_core::Size::new(px(wide), px(844.0));
        let (mut app, _) = crate::start_in::<Heard>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH), size(from));
        app.pause_clock().unwrap();
        app.drag_and_hold(&format!("label:{key}"), point(px(0.0), px(0.0)), nsh_testing::DragOptions::default()).unwrap();
        app.set_viewport(size(to)).unwrap();
        app.run_for(std::time::Duration::from_millis(1000)).unwrap();
        assert!(app.shows(&format!("said: on {pitch}")), "{key} {from} to {to}: {:?}", app.screen().texts());
        app.drop_held().unwrap();
        app.run_for(std::time::Duration::from_millis(1000)).unwrap();
        assert!(app.screen().texts().iter().any(|t| t.starts_with(&format!("said: on {pitch} off {pitch}"))), "{key} {from} to {to}: {:?}", app.screen().texts());
        let count = app.screen().count("role:button").unwrap();
        assert_eq!(count, keys, "{key} {from} to {to}");
    }
}
