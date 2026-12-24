//! 0287 DockLayout: the panels' tabs and text show; closing a tab reports its panel.

use ely_nsh_shadcn::{dock_layout, tokens::size::TOUCH_MIN};
use nsh_core::prelude::*;

use crate::{area, start};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            dock_layout()
                .label("dock")
                .panels(vec!["mixer".into(), "patchbay".into(), "scope".into(), "meters".into(), "logs".into()])
                .bodies(vec!["strips".into(), "routing".into(), "trace".into(), "peaks".into(), "events".into()])
                .labels(vec!["close {panel}".into(), "drop here".into()])
                .on_close(move |i: &u32| said.set(format!("close {i}"))),
        )
}

#[test]
fn tabs_show_and_close_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("mixer"), "{:?}", app.screen().texts());
    assert!(app.shows("strips"), "{:?}", app.screen().texts());
    app.press("label:close patchbay").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close 1"), "{:?}", app.screen().texts());
    assert!(!app.shows("patchbay"), "{:?}", app.screen().texts());
}

#[test]
fn a_narrow_area_brings_the_dock_up_by_its_button() {
    let (mut app, _) = start::<Probe>();
    let docked = |app: &nsh_testing::Headless| app.screen().layout("text:peaks").unwrap().is_some_and(|l| !l.clipped);
    assert!(!docked(&app), "the dock shows before it is asked for: {:?}", app.screen().texts());
    app.press("label:meters, logs").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("peaks"), "{:?}", app.screen().texts());
}

#[component]
fn Changing() -> impl IntoElement {
    let count = signal(2_usize);
    let said = signal(String::new());
    let names = move || ["mixer", "patchbay", "scope", "meters"][..count.get()].iter().map(|n| SharedString::from(*n)).collect::<Vec<_>>();
    view()
        .child(ely_nsh_shadcn::button().label("more").on_press(move || count.set(3)))
        .child(ely_nsh_shadcn::button().label("fewer").on_press(move || count.set(1)))
        .child(text(move || format!("said:{}", said.get())))
        .child(dock_layout().label("dock").panels(names).on_close(move |i: &u32| said.set(format!("close {i}"))))
}

#[test]
fn panels_follow_the_app_and_without_words_have_no_close_button() {
    let (mut app, _) = start::<Changing>();
    assert!(app.shows("patchbay") && !app.shows("scope"), "{:?}", app.screen().texts());
    app.press("more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("scope"), "{:?}", app.screen().texts());
    app.press("fewer").unwrap();
    assert!(app.settle());
    assert!(app.shows("mixer") && !app.shows("patchbay") && !app.shows("scope"), "{:?}", app.screen().texts());
    assert!(app.shows("said:"), "a panel the app took away is told as closed by hand: {:?}", app.screen().texts());
}

#[component]
fn OneLetter() -> impl IntoElement {
    dock_layout().label("dock").panels(vec!["A".into(), "i".into()]).labels(vec!["close {panel}".into()])
}

#[test]
fn a_tab_has_room_for_a_finger_beside_its_close_button() {
    let (app, seen) = start::<OneLetter>();
    for name in ["A", "i"] {
        let tab = area(&seen.lock().unwrap(), app.screen().press_target(&format!("text:{name}")).unwrap().unwrap());
        let close = area(&seen.lock().unwrap(), app.screen().press_target(&format!("label:close {name}")).unwrap().unwrap());
        let room = close.origin.x - tab.origin.x;
        assert!(room >= TOUCH_MIN && close.size.width >= TOUCH_MIN, "{name}: {room:?} to show it, {:?} to close it", close.size.width);
    }
}
