//! 0080 Tooltip: a press pins the hint, a second press lets it go.

use ely_nsh_shadcn::{tokens::size, tooltip};
use nsh_core::prelude::*;

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop, touch_target};

#[component]
fn Probe() -> impl IntoElement {
    let pinned = signal(false);
    view().child(tooltip().label("pad").text("attenuate by 20 dB").on_pin(move |p: &bool| pinned.set(*p))).child(text(move || format!("pinned:{}", pinned.get())))
}

#[test]
fn press_pins_the_hint() {
    let (mut app, _) = start::<Probe>();
    app.press("label:pad").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pinned:true") && app.shows("attenuate by 20 dB"), "{:?}", app.screen().texts());
    app.press("label:pad").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pinned:false"), "{:?}", app.screen().texts());
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(tooltip().label(LONG_LABEL)).child(view().flex_row().child(tooltip().label(LONG_LABEL)))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}

#[component]
fn Short() -> impl IntoElement {
    let (locked, pins) = (signal(false), signal(Vec::new()));
    view()
        .items_start()
        .child(tooltip().label("A").text("the first").disabled(locked).on_pin(move |p: &bool| pins.update(|all| all.push(*p))))
        .child(text(move || format!("pins:{:?}", pins.get())))
        .child(tooltip().label("silent").on_pin(move |p: &bool| pins.update(|all| all.push(*p))))
        .child(ely_nsh_shadcn::button().label("lock").on_press(move || locked.update(|l| *l = !*l)))
}

#[test]
fn a_short_label_is_wide_enough_to_touch() {
    let (app, seen) = start::<Short>();
    assert!(touch_target(&app, &seen, "label:A").width >= size::TOUCH_MIN);
}

#[test]
fn a_button_without_a_hint_opens_no_bubble() {
    let (mut app, _) = start::<Short>();
    app.press("label:silent").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pins:[]"), "{:?}", app.screen().texts());
    assert!(app.screen().texts().iter().all(|t| !t.is_empty()), "{:?}", app.screen().texts());
}

#[test]
fn a_hint_pinned_before_its_button_was_disabled_does_not_come_back_with_it() {
    let (mut app, _) = start::<Short>();
    app.press("label:A").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("the first"), "{:?}", app.screen().texts());
    for step in ["disabled", "enabled again"] {
        app.press("lock").unwrap();
        app.wait(std::time::Duration::from_millis(400)).unwrap();
        assert!(!app.shows("the first"), "{step}: {:?}", app.screen().texts());
        assert!(app.shows("pins:[true, false]"), "{step}: {:?}", app.screen().texts());
    }
}

#[component]
fn Nameless() -> impl IntoElement {
    let (named, pins) = (signal(true), signal(Vec::new()));
    view()
        .child(tooltip().label(move || SharedString::from(if named.get() { "pad" } else { " " })).text("the hint").on_pin(move |p: &bool| pins.update(|all| all.push(*p))))
        .child(text(move || format!("pins:{:?}", pins.get())))
        .child(ely_nsh_shadcn::button().label("rename").on_press(move || named.update(|n| *n = !*n)))
}

#[test]
fn a_button_that_lost_its_name_is_gone_with_its_pinned_hint() {
    let (mut app, _) = start::<Nameless>();
    app.press("label:pad").unwrap();
    assert!(app.settle(), "the app never settled");
    for buttons in [1, 2] {
        app.press("label:rename").unwrap();
        app.wait(std::time::Duration::from_millis(400)).unwrap();
        assert_eq!(app.screen().count("role:button").unwrap(), buttons, "{:?}", app.screen().texts());
        assert!(!app.shows("the hint") && app.shows("pins:[true, false]"), "{:?}", app.screen().texts());
    }
}
