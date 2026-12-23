//! 0166 Tabs: a press on a tab shows its panel; closing it falls back to its neighbor; closed tabs come back one by one.

use ely_nsh_shadcn::{TabsVariant, tabs, tokens::size::TOUCH_MIN};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(tabs().label("views").tabs(vec!["drums".into(), "bass".into()]).panels(vec!["panel a".into(), "panel b".into()]).close("close {tab}").on_change(move |i: &u32| got.set(*i as i64)).on_close(move |i: &u32| got.set(10 + *i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:bass").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("panel b"), "{:?}", app.screen().texts());
    app.press("label:close bass").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("panel a") && !app.shows("bass") && app.shows("got:0"), "{:?}", app.screen().texts());
}

#[test]
fn a_close_button_leaves_a_short_tab_room_for_a_finger() {
    let (app, _) = start::<Probe>();
    let left = |label: &str| app.screen().layout(label).unwrap().unwrap().bounds.origin.x;
    let free = left("label:close bass") - left("label:bass");
    assert!(free >= TOUCH_MIN, "{free:?}");
}

#[component]
fn Reopening() -> impl IntoElement {
    let said = signal(Vec::<String>::new());
    let note = move |what: &str, i: &u32| said.update(|s| s.push(format!("{what}{i}")));
    view()
        .child(
            tabs()
                .label("views")
                .tabs(vec!["one".into(), "two".into(), "three".into()])
                .panels(vec!["panel 1".into(), "panel 2".into(), "panel 3".into()])
                .current(1)
                .close("close {tab}")
                .add("reopen")
                .variant(TabsVariant::Line)
                .on_change(move |i: &u32| note("show", i))
                .on_close(move |i: &u32| note("close", i))
                .on_add(move |i: &u32| note("add", i)),
        )
        .child(text(move || format!("said:{}", said.get().join(" "))))
}

#[test]
fn all_closed_shows_no_panel_and_each_comes_back_in_its_place() {
    let (mut app, _) = start::<Reopening>();
    assert!(app.shows("panel 2") && !app.screen().enabled("label:reopen").unwrap(), "{:?}", app.screen().texts());
    app.press("label:close three").unwrap();
    assert!(app.settle());
    assert!(app.shows("panel 2"), "closing another tab leaves the panel: {:?}", app.screen().texts());
    for name in ["one", "two"] {
        app.press(&format!("label:close {name}")).unwrap();
        assert!(app.settle());
    }
    assert!(!app.shows("panel 1") && !app.shows("panel 2") && !app.shows("panel 3"), "{:?}", app.screen().texts());
    app.press("label:reopen").unwrap();
    assert!(app.settle());
    assert!(app.shows("one") && app.shows("panel 1") && !app.shows("two"), "{:?}", app.screen().texts());
    assert!(app.shows("said:close2 close0 close1 add0 show0"), "{:?}", app.screen().texts());
}

#[test]
fn closing_another_tab_leaves_the_panel_as_it_is() {
    let (mut app, seen) = start::<Reopening>();
    seen.lock().unwrap().clear();
    app.press("label:close three").unwrap();
    assert!(app.settle());
    let moved = seen.lock().unwrap().iter().filter(|item| matches!(item, nsh_core::MountItem::AnimationBindings { .. })).count();
    assert_eq!(moved, 0, "the panel slid in again");
}
